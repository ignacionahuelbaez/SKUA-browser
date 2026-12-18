//! macOS platform implementation

use winit::event_loop::EventLoopWindowTarget;
use crate::{PlatformResult, PlatformError, Window, WindowAttributes, ClipboardProvider, FileDialog, FileDialogOptions, FileDialogResult, NotificationProvider, Notification};

/// Initialize macOS platform
pub fn initialize() -> PlatformResult<()> {
    tracing::info!("macOS platform initialized");
    Ok(())
}

/// Create window using winit
pub fn create_window(attributes: WindowAttributes) -> PlatformResult<Box<dyn Window>> {
    Err(PlatformError::WindowCreation(
        "Use axis-ui crate to create windows from event loop".into()
    ))
}

/// Create window from event loop
pub fn create_winit_window(
    event_loop: &winit::event_loop::ActiveEventLoop,
    attributes: WindowAttributes,
) -> PlatformResult<Box<dyn Window>> {
    use crate::window::winit_backend::WinitWindowWrapper;

    let winit_attrs: winit::window::WindowAttributes = attributes.into();
    let window = event_loop.create_window(winit_attrs)
        .map_err(|e| PlatformError::WindowCreation(e.to_string()))?;

    Ok(Box::new(WinitWindowWrapper::new(window, None)))
}

/// Clipboard implementation using NSPasteboard
pub struct MacOSClipboard;

impl MacOSClipboard {
    pub fn new() -> PlatformResult<Self> {
        Ok(Self)
    }
}

impl ClipboardProvider for MacOSClipboard {
    fn read_text(&self) -> PlatformResult<String> {
        // TODO: Use cocoa::pasteboard or objc2
        Err(PlatformError::Clipboard("macOS clipboard not implemented".into()))
    }

    fn write_text(&self, _text: &str) -> PlatformResult<()> {
        Err(PlatformError::Clipboard("macOS clipboard not implemented".into()))
    }
}

/// File dialog using NSOpenPanel/NSSavePanel
pub struct MacOSFileDialog;

impl MacOSFileDialog {
    pub fn new() -> PlatformResult<Self> {
        Ok(Self)
    }
}

impl FileDialog for MacOSFileDialog {
    fn open_file(&self, _options: FileDialogOptions) -> PlatformResult<FileDialogResult> {
        Err(PlatformError::FileDialog("macOS file dialog not implemented".into()))
    }

    fn save_file(&self, _options: FileDialogOptions) -> PlatformResult<FileDialogResult> {
        Err(PlatformError::FileDialog("macOS file dialog not implemented".into()))
    }

    fn select_folder(&self, _options: FileDialogOptions) -> PlatformResult<FileDialogResult> {
        Err(PlatformError::FileDialog("macOS file dialog not implemented".into()))
    }
}

/// Notifications using NSUserNotification or UserNotifications framework
pub struct MacOSNotificationProvider;

impl MacOSNotificationProvider {
    pub fn new() -> PlatformResult<Self> {
        Ok(Self)
    }
}

impl NotificationProvider for MacOSNotificationProvider {
    fn send(&self, _notification: Notification) -> PlatformResult<()> {
        Err(PlatformError::Notification("macOS notifications not implemented".into()))
    }

    fn capabilities(&self) -> crate::notification::NotificationCapabilities {
        crate::notification::NotificationCapabilities::default()
    }
}

// Factory functions
pub fn create_clipboard() -> PlatformResult<Box<dyn ClipboardProvider>> {
    Ok(Box::new(MacOSClipboard::new()?))
}

pub fn create_file_dialog() -> PlatformResult<Box<dyn FileDialog>> {
    Ok(Box::new(MacOSFileDialog::new()?))
}

pub fn create_notification_provider() -> PlatformResult<Box<dyn NotificationProvider>> {
    Ok(Box::new(MacOSNotificationProvider::new()?))
}