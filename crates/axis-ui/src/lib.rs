//! axis-ui - User interface for AXIS Browser
//!
//! Implements the browser chrome (tabs, address bar, toolbar) using egui
//! and the main event loop using winit.

pub mod app;
pub mod chrome;
pub mod window;
pub mod theme;
pub mod error;

pub use app::AxisApp;
pub use chrome::Chrome;
pub use window::WindowManager;
pub use theme::Theme;
pub use error::{UiError, UiResult};

use tracing::info;

/// Initialize the UI subsystem
pub fn initialize() -> UiResult<()> {
    info!("Initializing UI subsystem");
    // Initialize tracing if not already done
    // tracing_subscriber::fmt::init();
    Ok(())
}

/// Run the main UI event loop
pub async fn run_app(app: AxisApp) -> UiResult<()> {
    app.run().await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_initialize() {
        initialize().unwrap();
    }
}