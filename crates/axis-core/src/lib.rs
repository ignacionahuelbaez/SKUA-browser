//! axis-core - Core browser logic
//!
//! This crate contains the fundamental building blocks of the browser:
//! - Browser instance and lifecycle management
//! - Tab management and state
//! - Navigation controller
//! - Configuration system
//! - Session persistence

pub mod browser;
pub mod config;
pub mod navigation;
pub mod tab;

pub use browser::{Browser, BrowserBuilder};
pub use config::{BrowserConfig, ConfigError};
pub use navigation::{NavigationController, NavigationError, NavigationAction};
pub use tab::{Tab, TabId, TabState};

/// Re-export commonly used types
pub type Result<T> = std::result::Result<T, AxisError>;

/// Core error type for axis-core
#[derive(Debug, thiserror::Error)]
pub enum AxisError {
    #[error("Configuration error: {0}")]
    Config(#[from] ConfigError),

    #[error("Navigation error: {0}")]
    Navigation(#[from] NavigationError),

    #[error("Tab error: {0}")]
    Tab(String),

    #[error("Browser error: {0}")]
    Browser(String),

    #[error("Platform error: {0}")]
    Platform(#[from] axis_platform::PlatformError),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("URL parse error: {0}")]
    UrlParse(#[from] url::ParseError),

    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_display() {
        let err = AxisError::Browser("test error".into());
        assert_eq!(err.to_string(), "Browser error: test error");
    }
}