use std::{path::Path, time::Duration};

use anyhow::{Context, Result, ensure};
use dtor::dtor;
use gai_rs::{
    domain::{ModelProviderClient, ModelProviderClientError},
    infra::model_provider::OllamaClient,
    root_include_str,
};
use rstest::{fixture, rstest};
use serde_json::json;
use testcontainers::{
    ContainerAsync, GenericBuildableImage, GenericImage, Healthcheck, ImageExt,
    core::{
        AccessMode, BuildImageOptions, CmdWaitFor, ExecCommand, IntoContainerPort, Mount, WaitFor,
    },
    runners::{AsyncBuilder, AsyncRunner},
};
use tokio::sync::OnceCell;

pub mod ollama_container {
    use super::*;

    struct OllamaContainer {
        pub inner: ContainerAsync<GenericImage>,
        port: u16,
    }

    impl OllamaContainer {
        pub async fn pull_model(&self, model_name: &str) -> Result<()> {
            let command = ExecCommand::new(vec!["ollama", "pull", model_name])
                .with_cmd_ready_condition(CmdWaitFor::exit());

            self.inner
                .exec(command)
                .await
                .context("failed to pull model")?;

            Ok(())
        }
        pub async fn get_url(&self) -> Result<String> {
            let host = self
                .inner
                .get_host()
                .await
                .context("failed to get ollama host")?;
            let port = self
                .inner
                .get_host_port_ipv4(self.port)
                .await
                .context("failed to get ollama port")?;

            let url = format!("http://{}:{}", host, port);

            Ok(url)
        }
        fn default_model() -> String {
            String::from("qwen3:0.6b")
        }
    }

    struct OllamaImage {
        pub inner: GenericImage,
    }

    impl OllamaImage {
        pub async fn build(tag: impl AsRef<str>) -> Result<Self> {
            let tag = tag.as_ref();
            let build_option = BuildImageOptions::new()
                .with_skip_if_exists(true)
                .with_build_arg("OLLAMA_VERSION", tag);
            let image = GenericBuildableImage::new("gai/ollama", tag)
                .with_dockerfile_string(root_include_str!("container/test/ollama.containerfile"))
                .build_image_with(build_option)
                .await?;

            Ok(Self { inner: image })
        }
        pub async fn run(self, port: u16, mount: Option<Mount>) -> Result<OllamaContainer> {
            let image = self
                .inner
                .with_exposed_port(port.tcp())
                .with_wait_for(WaitFor::healthcheck());
            let healthcheck = Healthcheck::cmd_shell("curl -f http://localhost:11434/api/version")
                .with_interval(Duration::from_secs(5))
                .with_timeout(Duration::from_secs(3))
                .with_retries(5)
                .with_start_period(Duration::from_secs(1));
            let mut container_builder = image
                .with_startup_timeout(Self::default_startup_timeout())
                .with_health_check(healthcheck);
            if let Some(mount) = mount {
                container_builder = container_builder.with_mount(mount);
            }
            let container = container_builder.start().await?;
            let res = OllamaContainer {
                inner: container,
                port,
            };
            Ok(res)
        }
        pub fn default_tag() -> String {
            String::from("0.20.2")
        }
        pub fn default_port() -> u16 {
            11434
        }
        pub fn default_startup_timeout() -> Duration {
            Duration::from_secs(30)
        }
    }

    static OLLAMA_CONTAINER: OnceCell<OllamaContainer> = OnceCell::const_new();

    #[fixture]
    pub async fn ollama_container() -> &'static OllamaContainer {
        OLLAMA_CONTAINER
            .get_or_init(|| async {
                let tag = OllamaImage::default_tag();
                let port = OllamaImage::default_port();

                let model_name = OllamaContainer::default_model();

                let ollama_data_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("data/ollama");
                if !ollama_data_dir.exists() {
                    std::fs::create_dir_all(&ollama_data_dir)
                        .with_context(|| {
                            format!(
                                "failed to create ollama data dir at {}",
                                ollama_data_dir.display()
                            )
                        })
                        .unwrap();
                }

                let mount = Mount::bind_mount(ollama_data_dir.to_string_lossy(), "/root/.ollama")
                    .with_access_mode(AccessMode::ReadWrite);
                let image = OllamaImage::build(tag)
                    .await
                    .context("failed to build ollama image")
                    .unwrap();
                let container = image
                    .run(port, Some(mount))
                    .await
                    .context("failed to start ollama container")
                    .unwrap();

                container
                    .pull_model(&model_name)
                    .await
                    .with_context(|| format!("failed to pull model {}", model_name))
                    .unwrap();
                container
            })
            .await
    }

    #[fixture]
    pub async fn ollama_url(#[future(awt)] ollama_container: &OllamaContainer) -> String {
        ollama_container
            .get_url()
            .await
            .context("failed to get ollama url")
            .unwrap()
    }

    #[rstest]
    #[tokio::test]
    #[ignore = "requires ollama container"]
    async fn test_ollama_connectivity(#[future(awt)] ollama_url: String) -> Result<()> {
        let model_name = OllamaContainer::default_model();
        let client = OllamaClient::new(ollama_url, 60);

        // check if Ollama is running
        let is_running = client.is_running().await;
        ensure!(is_running, "Ollama server should be running");

        // check if model is available
        let has_model = client
            .has_model(&model_name)
            .await
            .context("has_model should success")?;
        ensure!(has_model, "model {} should be available", model_name);

        // list models
        let models = client
            .list_models()
            .await
            .context("list_models should success")?;
        assert!(
            models.contains(&model_name),
            "model {} should be in the list",
            model_name
        );

        // generation test
        let response = client
            .generate(&model_name, "Say hello in one word")
            .await
            .context("generate should success")?;
        assert!(
            !response.trim().is_empty(),
            "model response should not be empty"
        );

        Ok(())
    }

    #[dtor]
    fn cleanup() {
        if let Some(container) = OLLAMA_CONTAINER.get() {
            let container_id = container.inner.id();
            std::process::Command::new("docker")
                .args(["container", "rm", "-f", container_id])
                .output()
                .expect("failed to stop ollama container");
        }
    }
}

pub mod mock {
    use mockito::{Request, Server, ServerGuard};

    use super::*;

    #[fixture]
    pub fn valid_models() -> Vec<String> {
        vec![
            "model1:latest".into(),
            "model2:latest".into(),
            "model3:latest".into(),
        ]
    }

    #[fixture]
    pub fn existed_model() -> String {
        "model1:latest".into()
    }

    #[fixture]
    pub fn not_existed_model() -> String {
        "not-existed".into()
    }

    #[fixture]
    pub fn valid_generate_response() -> String {
        "This is a test response".into()
    }

    #[fixture]
    pub fn prompt() -> String {
        "test prompt".into()
    }

    #[fixture]
    pub async fn ollama_server(
        #[from(valid_models)] models: Vec<String>,
        #[from(valid_generate_response)] generate_response: String,
    ) -> ServerGuard {
        let mut mock_server = Server::new_async().await;

        let mock_response =
            json!({ "models": models.iter().map(|m| json!({ "name": m })).collect::<Vec<_>>() });
        mock_server
            .mock("GET", "/api/tags")
            .with_status(200)
            .with_header("content-type", "application/json")
            .with_body(mock_response.to_string())
            .create_async()
            .await;

        let mock_response = json!({
            "response": generate_response
        });
        let status_code_callback = move |request: &Request| {
            let Ok(body) = request.body() else {
                return 400;
            };

            let Ok(body) = serde_json::from_slice::<serde_json::Value>(body) else {
                return 400;
            };

            let Some(model) = body.get("model").and_then(|m| m.as_str()) else {
                return 400;
            };
            let Some(_) = body.get("prompt") else {
                return 400;
            };

            if !models.contains(&model.to_string()) {
                return 404;
            }

            200
        };
        mock_server
            .mock("POST", "/api/generate")
            .with_status_code_from_request(status_code_callback)
            .with_header("content-type", "application/json")
            .with_body(mock_response.to_string())
            .create_async()
            .await;

        mock_server
    }

    #[fixture]
    pub async fn ollama_server_with_empty_models(
        #[from(valid_generate_response)] generate_response: String,
    ) -> ServerGuard {
        let models = Vec::new();
        let mut mock_server = Server::new_async().await;

        let mock_response = json!({ "models": models.clone() });
        mock_server
            .mock("GET", "/api/tags")
            .with_status(200)
            .with_header("content-type", "application/json")
            .with_body(mock_response.to_string())
            .create_async()
            .await;

        let mock_response = json!({
            "response": generate_response
        });
        let status_code_callback = move |request: &Request| {
            let Ok(body) = request.body() else {
                return 400;
            };

            let Ok(body) = serde_json::from_slice::<serde_json::Value>(body) else {
                return 400;
            };

            let Some(model) = body.get("model").and_then(|m| m.as_str()) else {
                return 400;
            };
            let Some(_) = body.get("prompt") else {
                return 400;
            };

            if !models.contains(&model.to_string()) {
                return 404;
            }

            200
        };
        mock_server
            .mock("POST", "/api/generate")
            .with_status_code_from_request(status_code_callback)
            .with_header("content-type", "application/json")
            .with_body(mock_response.to_string())
            .create_async()
            .await;

        mock_server
    }

    #[fixture]
    pub async fn ollama_server_with_invalid_response() -> ServerGuard {
        let mut mock_server = Server::new_async().await;

        mock_server
            .mock("GET", "/api/tags")
            .with_status(200)
            .with_header("content-type", "application/json")
            .with_body(b"invalid")
            .create_async()
            .await;

        mock_server
            .mock("POST", "/api/generate")
            .with_status(200)
            .with_header("content-type", "application/json")
            .with_body(b"invalid")
            .create_async()
            .await;

        mock_server
    }

    #[rstest]
    #[tokio::test]
    async fn test_is_running(#[future(awt)] ollama_server: ServerGuard) {
        let url = ollama_server.url();
        let client = OllamaClient::new(url, 60);

        let is_running = client.is_running().await;
        assert!(is_running, "is_running should return true");
    }

    mod list_models {
        use super::*;

        #[rstest]
        #[tokio::test]
        async fn test_with_valid_response(
            #[future(awt)] ollama_server: ServerGuard,
            #[from(valid_models)] models: Vec<String>,
        ) -> Result<()> {
            let client = OllamaClient::new(ollama_server.url(), 60);

            let res = client
                .list_models()
                .await
                .context("list models should success")?;
            assert_eq!(
                res, models,
                "list_models should give {:?} instead of {:?}",
                models, res
            );
            Ok(())
        }

        #[tokio::test]
        async fn test_with_network_error() -> Result<()> {
            let client = OllamaClient::new("http://nonexist", 60);
            let err = client
                .list_models()
                .await
                .err()
                .context("list models should fail")?;
            assert!(
                matches!(err, ModelProviderClientError::Network(_)),
                "error should be ModelProviderClientError::Network"
            );

            Ok(())
        }

        #[rstest]
        #[tokio::test]
        async fn test_with_invalid_response(
            #[from(ollama_server_with_invalid_response)]
            #[future(awt)]
            ollama_server: ServerGuard,
        ) -> Result<()> {
            let client = OllamaClient::new(ollama_server.url(), 60);

            let err = client
                .list_models()
                .await
                .err()
                .context("list models should fail")?;
            assert!(
                matches!(err, ModelProviderClientError::Response(_)),
                "error should be ModelProviderClientError::Response"
            );

            Ok(())
        }
    }

    mod generate {
        use super::*;

        #[rstest]
        #[tokio::test]
        async fn test_with_valid_response(
            #[future(awt)] ollama_server: ServerGuard,
            #[from(valid_generate_response)] generate_response: String,
            #[from(existed_model)] model: String,
            prompt: String,
        ) -> Result<()> {
            let client = OllamaClient::new(ollama_server.url(), 60);

            let res = client
                .generate(&model, &prompt)
                .await
                .context("generate should success")?;

            assert_eq!(
                res, generate_response,
                "generate result should be {} instead of {}",
                generate_response, res
            );

            Ok(())
        }

        #[rstest]
        #[tokio::test]
        async fn test_with_network_error(
            #[from(existed_model)] model: String,
            prompt: String,
        ) -> Result<()> {
            let client = OllamaClient::new("http://nonexist", 60);
            let err = client
                .generate(&model, &prompt)
                .await
                .err()
                .context("generate should fail")?;
            assert!(
                matches!(err, ModelProviderClientError::Network(_)),
                "error should be ModelProviderClientError::Network"
            );

            Ok(())
        }

        #[rstest]
        #[tokio::test]
        async fn test_with_invalid_response(
            #[from(ollama_server_with_invalid_response)]
            #[future(awt)]
            ollama_server: ServerGuard,
            #[from(existed_model)] model: String,
            prompt: String,
        ) -> Result<()> {
            let client = OllamaClient::new(ollama_server.url(), 60);

            let err = client
                .generate(&model, &prompt)
                .await
                .err()
                .context("generate should fail")?;

            assert!(
                matches!(err, ModelProviderClientError::Response(_)),
                "error should be ModelProviderClientError::Response"
            );
            Ok(())
        }
    }

    mod has_model {
        use super::*;

        #[rstest]
        #[tokio::test]
        async fn test_with_existed_model(
            #[future(awt)] ollama_server: ServerGuard,
            #[from(existed_model)] model: String,
        ) -> Result<()> {
            let client = OllamaClient::new(ollama_server.url(), 60);

            let has_model = client
                .has_model(&model)
                .await
                .context("has model should success")?;
            assert!(has_model, "{} should exist", model);

            Ok(())
        }

        #[rstest]
        #[tokio::test]
        async fn test_with_non_existed_model(
            #[future(awt)] ollama_server: ServerGuard,
            #[from(not_existed_model)] model: String,
        ) -> Result<()> {
            let client = OllamaClient::new(ollama_server.url(), 60);

            let has_model = client
                .has_model(&model)
                .await
                .context("has model should success")?;
            assert!(!has_model, "{} should not exist", model);

            Ok(())
        }
    }
}
