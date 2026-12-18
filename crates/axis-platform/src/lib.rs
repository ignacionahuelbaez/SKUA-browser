//! axis-platform - Platform abstraction layer
//!
//! Provides unified interfaces for:
//! - Window creation and management
//! - Clipboard access
//! - File dialogs
//! - Notifications
//! - System integration

pub mod window;
pub mod clipboard;
pub mod file_dialog;
pub mod notification;
pub mod error;

pub use error::{PlatformError, PlatformResult};
pub use window::{Window, WindowBuilder, WindowHandle, WindowEvent, WindowAttributes};
pub use clipboard::{Clipboard, ClipboardProvider};
pub use file_dialog::{FileDialog, FileDialogOptions, FileDialogResult};
pub use notification::{Notification, NotificationBuilder, NotificationProvider};

/// Platform-specific implementations
#[cfg(target_os = "linux")]
pub mod linux;

#[cfg(target_os = "macos")]
pub mod macos;

#[cfg(target_os = "windows")]
pub mod windows;

/// Get the platform name
pub fn platform_name() -> &'static str {
    if cfg!(target_os = "linux") {
        "linux"
    } else if cfg!(target_os = "macos") {
        "macos"
    } else if cfg!(target_os = "windows") {
        "windows"
    } else {
        "unknown"
    }
}

/// Initialize platform-specific subsystems
pub fn initialize() -> PlatformResult<()> {
    tracing::info!("Initializing platform: {}", platform_name());

    #[cfg(target_os = "linux")]
    {
        linux::initialize()?;
    }

    #[cfg(target_os = "macos")]
    {
        macos::initialize()?;
    }

    #[cfg(target_os = "windows")]
    {
        windows::initialize()?;
    }

    Ok(())
}

/// Create the default window implementation for the current platform
pub fn create_window(attributes: WindowAttributes) -> PlatformResult<Box<dyn Window>> {
    #[cfg(target_os = "linux")]
    {
        return linux::create_window(attributes);
    }

    #[cfg(target_os = "macos")]
    {
        return macos::create_window(attributes);
    }

    #[cfg(target_os = "windows")]
    {
        return windows::create_window(attributes);
    }

    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        return Err(PlatformError::UnsupportedPlatform);
    }
}

/// Create the default clipboard provider
pub fn create_clipboard() -> PlatformResult<Box<dyn ClipboardProvider>> {
    #[cfg(target_os = "linux")]
    {
        return linux::create_clipboard();
    }

    #[cfg(target_os = "macos")]
    {
        return macos::create_clipboard();
    }

    #[cfg(target_os = "windows")]
    {
        return windows::create_clipboard();
    }

    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        return Err(PlatformError::UnsupportedPlatform);
    }
}

/// Create the default file dialog implementation
pub fn create_file_dialog() -> PlatformResult<Box<dyn FileDialog>> {
    #[cfg(target_os = "linux")]
    {
        return linux::create_file_dialog();
    }

    #[cfg(target_os = "macos")]
    {
        return macos::create_file_dialog();
    }

    #[cfg(target_os = "windows")]
    {
        return windows::create_file_dialog();
    }

    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        return Err(PlatformError::UnsupportedPlatform);
    }
}

/// Create the default notification provider
pub fn create_notification_provider() -> PlatformResult<Box<dyn NotificationProvider>> {
    #[cfg(target_os = "linux")]
    {
        return linux::create_notification_provider();
    }

    #[cfg(target_os = "macos")]
    {
        return macos::create_notification_provider();
    }

    #[cfg(target_os = "windows")]
    {
        return windows::create_notification_provider();
    }

    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        return Err(PlatformError::UnsupportedPlatform);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_platform_name() {
        let name = platform_name();
        assert!(!name.is_empty());
        assert_ne!(name, "unknown");
    }
}