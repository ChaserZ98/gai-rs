use anyhow::{Context, Result};
use assert_cmd::Command;
use mockito::ServerGuard;
use rstest::rstest;

use crate::integration_tests::infra::model_provider::ollama::mock::{
    existed_model, ollama_server, valid_generate_response, valid_models,
};

#[rstest]
#[tokio::test]
async fn test_cli_app() -> Result<()> {
    let mut cmd = Command::cargo_bin("gai").context("failed to get binary path")?;
    cmd.arg("--help");
    let output = cmd.output().context("failed to execute command")?;
    assert!(output.status.success(), "command should succeed");
    Ok(())
}

mod list_models {
    use crate::integration_tests::infra::model_provider::ollama::mock::ollama_server_with_empty_models;

    use super::*;

    #[rstest]
    #[tokio::test]
    async fn test_valid_models(
        #[future(awt)] ollama_server: ServerGuard,
        #[from(valid_models)] models: Vec<String>,
    ) -> Result<()> {
        let mut cmd = Command::cargo_bin("gai").context("failed to get binary path")?;
        cmd.arg("list-models");
        cmd.args(["--addr", &ollama_server.url()]);
        let output = cmd.output().context("failed to execute command")?;
        assert!(
            output.status.success(),
            "command failed:\n{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let res = String::from_utf8_lossy(&output.stdout);
        let lines = res.lines().collect::<Vec<_>>();
        assert_eq!(
            lines.len() - 1,
            models.len(),
            "there should be {} models",
            models.len()
        );
        for i in 0..models.len() {
            assert!(
                lines[i + 1].contains(&models[i]),
                "model {} should be in the list",
                models[i]
            );
        }
        Ok(())
    }

    #[rstest]
    #[tokio::test]
    async fn test_empty_models(
        #[from(ollama_server_with_empty_models)]
        #[future(awt)]
        ollama_server: ServerGuard,
    ) -> Result<()> {
        let mut cmd = Command::cargo_bin("gai").context("failed to get binary path")?;
        cmd.arg("list-models");
        cmd.args(["--addr", &ollama_server.url()]);
        let output = cmd.output().context("failed to execute command")?;
        assert!(
            output.status.success(),
            "command failed:\n{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let res = String::from_utf8_lossy(&output.stdout);
        let lines = res.lines().collect::<Vec<_>>();
        assert_eq!(lines.len() - 1, 0, "there should be {} models", 0);
        assert_eq!(lines[0], "No models founds");
        Ok(())
    }
}

mod generate {
    use crate::integration_tests::infra::vcs::local_git::{
        LocalGitRepo, local_git_repo, local_git_repo_with_one_commit_and_one_change,
    };

    use super::*;

    #[rstest]
    #[tokio::test]
    async fn test_valid_response(
        #[future(awt)] ollama_server: ServerGuard,
        #[from(existed_model)] model: String,
        #[from(valid_generate_response)] response: String,
        #[from(local_git_repo_with_one_commit_and_one_change)] repo: LocalGitRepo,
    ) -> Result<()> {
        let mut cmd = Command::cargo_bin("gai").context("failed to get binary path")?;
        cmd.current_dir(repo.temp_dir.path());
        cmd.arg("generate");
        cmd.args(["--addr", &ollama_server.url()]);
        cmd.args(["--model", &model]);
        let output = cmd.output().context("failed to execute command")?;
        assert!(
            output.status.success(),
            "command failed:\n{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let res = String::from_utf8_lossy(&output.stdout);
        assert_eq!(res.trim_end(), response, "response should be {}", response);
        Ok(())
    }

    #[rstest]
    #[tokio::test]
    async fn test_no_staged_changes_detected(
        #[future(awt)] ollama_server: ServerGuard,
        #[from(existed_model)] model: String,
        #[from(local_git_repo)] repo: LocalGitRepo,
    ) -> Result<()> {
        let mut cmd = Command::cargo_bin("gai").context("failed to get binary path")?;
        cmd.current_dir(repo.temp_dir.path());
        cmd.arg("generate");
        cmd.args(["--addr", &ollama_server.url()]);
        cmd.args(["--model", &model]);
        let output = cmd.output().context("failed to execute command")?;
        assert!(
            output.status.success(),
            "command failed:\n{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let res = String::from_utf8_lossy(&output.stderr);
        let response = "no staged changes detected";
        assert_eq!(res.trim_end(), response, "response should be {}", response);
        Ok(())
    }
}
