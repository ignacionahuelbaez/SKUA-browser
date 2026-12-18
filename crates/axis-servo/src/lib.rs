//! axis-servo - Servo WebView integration
//!
//! This crate provides a safe, ergonomic Rust wrapper around servo-webview
//! for embedding the Servo rendering engine in SKUA Browser.

#[cfg(feature = "servo")]
pub mod webview;
#[cfg(feature = "servo")]
pub mod embedder;
pub mod ipc;
pub mod error;

#[cfg(feature = "servo")]
pub use webview::{ServoWebView, WebViewConfig, WebViewHandle};
#[cfg(feature = "servo")]
pub use embedder::{AxisEmbedder, EmbedderConfig};
pub use error::{ServoError, ServoResult};
pub use ipc::{IpcMessage, IpcChannel};

use std::sync::OnceLock;
use tracing::info;

/// Global Servo initialization state
static SERVO_INIT: OnceLock<()> = OnceLock::new();

/// Initialize Servo engine (must be called once before creating WebViews)
pub fn initialize_servo() -> ServoResult<()> {
    SERVO_INIT.get_or_try_init(|| {
        info!("Initializing Servo engine");

        #[cfg(feature = "servo")]
        {
            // Initialize logging for Servo
            // servo_webview::initialize()?;

            // Set up any global Servo preferences
            // servo_webview::set_preference("dom.webcomponents.enabled", true)?;
        }

        #[cfg(not(feature = "servo"))]
        {
            info!("Servo WebView feature not enabled - using stub implementation");
        }

        info!("Servo engine initialized successfully");
        Ok(())
    })?;

    Ok(())
}

/// Check if Servo is initialized
pub fn is_initialized() -> bool {
    SERVO_INIT.get().is_some()
}

/// Shutdown Servo engine
pub fn shutdown_servo() {
    if SERVO_INIT.get().is_some() {
        info!("Shutting down Servo engine");
        // Note: OnceLock doesn't support reset, so this is a no-op in practice
        // For full shutdown, the process should exit
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_initialize_idempotent() {
        // initialize_servo should be idempotent
        let result1 = initialize_servo();
        let result2 = initialize_servo();
        assert!(result1.is_ok());
        assert!(result2.is_ok());
    }

    #[test]
    fn test_is_initialized() {
        initialize_servo().unwrap();
        assert!(is_initialized());
    }
}