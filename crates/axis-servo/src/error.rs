//! Servo integration errors

use thiserror::Error;

/// Servo-specific errors
#[derive(Debug, Error)]
pub enum ServoError {
    #[error("Servo not initialized")]
    NotInitialized,

    #[error("Servo initialization failed: {0}")]
    InitializationFailed(String),

    #[error("WebView creation failed: {0}")]
    WebViewCreationFailed(String),

    #[error("WebView not found: {0}")]
    WebViewNotFound(String),

    #[error("Navigation failed: {0}")]
    NavigationFailed(String),

    #[error("JavaScript evaluation failed: {0}")]
    JsEvaluationFailed(String),

    #[error("IPC error: {0}")]
    IpcError(String),

    #[error("Invalid handle: {0}")]
    InvalidHandle(String),

    #[error("Embedder error: {0}")]
    EmbedderError(String),

    #[error("Configuration error: {0}")]
    ConfigurationError(String),

    #[error("Platform error: {0}")]
    PlatformError(#[from] axis_platform::PlatformError),

    #[error("URL parse error: {0}")]
    UrlParse(#[from] url::ParseError),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Servo WebView error: {0}")]
    ServoWebView(String),
}

/// Result type for Servo operations
pub type ServoResult<T> = std::result::Result<T, ServoError>;