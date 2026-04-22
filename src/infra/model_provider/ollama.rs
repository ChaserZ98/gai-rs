use std::time::Duration;

use anyhow::Result;
use reqwest::Client;
use serde::Deserialize;
use serde_json::json;

use crate::domain::{ModelProviderClient, ModelProviderClientError};

/// HTTP client for communicating with Ollama API
#[derive(Debug, Clone)]
pub struct OllamaClient {
    client: Client,
    base_url: String,
}

impl OllamaClient {
    pub fn new(addr: impl AsRef<str>, timeout: u64) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(timeout)) // 5 minute timeout for long operations
            .build()
            .expect("Failed to create HTTP client");

        let base_url = String::from(addr.as_ref());

        Self { client, base_url }
    }
}

#[derive(Deserialize)]
struct GenerateResponse {
    response: String,
}

#[derive(Deserialize)]
struct ModelInfo {
    name: String,
}

#[derive(Deserialize)]
struct ModelsResponse {
    models: Vec<ModelInfo>,
}

#[async_trait::async_trait]
impl ModelProviderClient for OllamaClient {
    async fn is_running(&self) -> bool {
        let url = format!("{}/api/tags", self.base_url);
        self.client.get(&url).send().await.is_ok()
    }

    async fn generate(
        &self,
        model_name: &str,
        prompt: &str,
    ) -> Result<String, ModelProviderClientError> {
        let url = format!("{}/api/generate", self.base_url);

        let payload = json!({
            "model": model_name,
            "prompt": prompt,
            "stream": false,
            "options": {
                "temperature": 0.7,
                "top_p": 0.9,
                // max number of tokens to generate
                "num_predict": 200
            },
            "think": false
        });

        let response = self
            .client
            .post(&url)
            .json(&payload)
            .send()
            .await
            .map_err(|e| ModelProviderClientError::Network(e.into()))?;

        if !response.status().is_success() {
            return Err(ModelProviderClientError::Request {
                status: response.status().into(),
                message: response.text().await.unwrap_or_default(),
            });
        }

        let generate_response: GenerateResponse = response.json().await.map_err(|e| {
            ModelProviderClientError::Response(format!("failed to parse response: {}", e).into())
        })?;

        Ok(generate_response.response)
    }

    async fn list_models(&self) -> Result<Vec<String>, ModelProviderClientError> {
        let url = format!("{}/api/tags", self.base_url);

        let response = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|e| ModelProviderClientError::Network(e.into()))?;

        if !response.status().is_success() {
            return Err(ModelProviderClientError::Request {
                status: response.status().into(),
                message: response.text().await.unwrap_or_default(),
            });
        }

        let models_response: ModelsResponse = response.json().await.map_err(|e| {
            ModelProviderClientError::Response(format!("failed to parse response: {}", e).into())
        })?;

        let models = models_response.models.into_iter().map(|m| m.name).collect();

        Ok(models)
    }

    async fn has_model(&self, model_name: &str) -> Result<bool, ModelProviderClientError> {
        let models = self.list_models().await?;
        Ok(models.iter().any(|m| m == model_name))
    }
}
