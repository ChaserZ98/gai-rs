use serde::Deserialize;

use crate::{domain::ModelProviderClient, infra::model_provider::OllamaClient};

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum ModelProviderConfig {
    Ollama(OllamaConfig),
}

impl Default for ModelProviderConfig {
    fn default() -> Self {
        Self::Ollama(OllamaConfig::default())
    }
}

impl ModelProviderConfig {
    pub fn build_client(&self) -> Box<dyn ModelProviderClient> {
        match self {
            Self::Ollama(config) => {
                let ollama_client = OllamaClient::new(config.addr.as_str(), config.timeout);
                Box::new(ollama_client)
            }
        }
    }
    pub fn model(&self) -> &str {
        match self {
            Self::Ollama(config) => &config.model,
        }
    }
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct OllamaConfig {
    pub model: String,
    pub addr: String,
    pub timeout: u64,
}

impl OllamaConfig {
    fn default_model() -> String {
        "gemma3:4b".to_string()
    }
    fn default_addr() -> String {
        "http://localhost:11434".to_string()
    }
    fn default_timeout() -> u64 {
        60
    }
}

impl Default for OllamaConfig {
    fn default() -> Self {
        Self {
            model: Self::default_model(),
            addr: Self::default_addr(),
            timeout: Self::default_timeout(),
        }
    }
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    use super::*;

    #[test]
    fn test_ollama_config_default() {
        let config = OllamaConfig::default();

        let default_model = OllamaConfig::default_model();
        let default_addr = OllamaConfig::default_addr();
        let default_timeout = OllamaConfig::default_timeout();

        assert_eq!(
            config.model, default_model,
            "model should be {} instead of {}",
            default_model, config.model
        );
        assert_eq!(
            config.addr, default_addr,
            "model should be {} instead of {}",
            default_model, config.addr
        );
        assert_eq!(
            config.timeout, default_timeout,
            "timeout should be {} instead of {}",
            default_timeout, config.timeout
        );
    }

    #[test]
    fn test_model_provider_config_default() {
        let config = ModelProviderConfig::default();

        let default_model = OllamaConfig::default_model();
        let default_addr = OllamaConfig::default_addr();
        let default_timeout = OllamaConfig::default_timeout();

        match config {
            ModelProviderConfig::Ollama(ollama_config) => {
                assert_eq!(ollama_config.model, default_model);
                assert_eq!(ollama_config.addr, default_addr);
                assert_eq!(ollama_config.timeout, default_timeout);
            }
        }
    }

    #[test]
    fn test_model_provider_config_model() {
        let target_model = "mistral:7b";
        let config = ModelProviderConfig::Ollama(OllamaConfig {
            model: String::from(target_model),
            addr: "http://localhost:11434".to_string(),
            timeout: 60,
        });
        let model = config.model();
        assert_eq!(
            model, target_model,
            "model should be {target_model} instead of {model}"
        );
    }

    #[tokio::test]
    async fn test_model_provider_config_build_client() {
        let ollama_config = OllamaConfig {
            model: "test-model".to_string(),
            addr: "http://localhost:11434".to_string(),
            timeout: 60,
        };
        let config = ModelProviderConfig::Ollama(ollama_config);
        let _ = config.build_client();
    }
}
