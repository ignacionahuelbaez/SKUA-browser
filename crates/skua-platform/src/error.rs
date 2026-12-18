//! Platform errors

use thiserror::Error;

/// Platform-specific errors
#[derive(Debug, Error)]
pub enum PlatformError {
    #[error("Unsupported platform")]
    UnsupportedPlatform,

    #[error("Window creation failed: {0}")]
    WindowCreation(String),

    #[error("Window not found: {0}")]
    WindowNotFound(String),

    #[error("Clipboard error: {0}")]
    Clipboard(String),

    #[error("File dialog error: {0}")]
    FileDialog(String),

    #[error("Notification error: {0}")]
    Notification(String),

    #[error("Initialization failed: {0}")]
    Initialization(String),

    #[error("Invalid handle: {0}")]
    InvalidHandle(String),

    #[error("Permission denied: {0}")]
    PermissionDenied(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

/// Result type for platform operations
pub type PlatformResult<T> = std::result::Result<T, PlatformError>;