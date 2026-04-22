#[derive(Debug, thiserror::Error)]
pub enum ModelProviderClientError {
    #[error("model {model_name} not found")]
    ModelNotFound { model_name: String },
    #[error("network error")]
    Network(#[source] Box<dyn std::error::Error + Send + Sync>),
    #[error("request failed with status {status}: {message}")]
    Request { status: u16, message: String },
    #[error(transparent)]
    Response(Box<dyn std::error::Error + Send + Sync>),
    #[error(transparent)]
    Client(Box<dyn std::error::Error + Send + Sync>),
}

#[async_trait::async_trait]
pub trait ModelProviderClient {
    async fn is_running(&self) -> bool;
    async fn generate(
        &self,
        model_name: &str,
        prompt: &str,
    ) -> Result<String, ModelProviderClientError>;
    async fn list_models(&self) -> Result<Vec<String>, ModelProviderClientError>;
    async fn has_model(&self, model_name: &str) -> Result<bool, ModelProviderClientError>;
}
