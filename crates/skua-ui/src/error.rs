//! UI errors

use thiserror::Error;

/// UI-specific errors
#[derive(Debug, Error)]
pub enum UiError {
    #[error("Window creation failed: {0}")]
    WindowCreation(String),

    #[error("Event loop error: {0}")]
    EventLoop(String),

    #[error("Egui error: {0}")]
    Egui(String),

    #[error("Platform error: {0}")]
    Platform(#[from] axis_platform::PlatformError),

    #[error("Core error: {0}")]
    Core(#[from] axis_core::AxisError),

    #[error("Servo error: {0}")]
    Servo(#[from] axis_servo::ServoError),

    #[error("Configuration error: {0}")]
    Config(String),

    #[error("Theme error: {0}")]
    Theme(String),

    #[error("Image loading error: {0}")]
    ImageLoad(String),
}

/// Result type for UI operations
pub type UiResult<T> = std::result::Result<T, UiError>;