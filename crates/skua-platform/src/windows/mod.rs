//! Windows platform implementation

use winit::event_loop::EventLoopWindowTarget;
use crate::{PlatformResult, PlatformError, Window, WindowAttributes, ClipboardProvider, FileDialog, FileDialogOptions, FileDialogResult, NotificationProvider, Notification};

/// Initialize Windows platform
pub fn initialize() -> PlatformResult<()> {
    tracing::info!("Windows platform initialized");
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

/// Clipboard implementation using Windows API
pub struct WindowsClipboard;

impl WindowsClipboard {
    pub fn new() -> PlatformResult<Self> {
        Ok(Self)
    }
}

impl ClipboardProvider for WindowsClipboard {
    fn read_text(&self) -> PlatformResult<String> {
        // TODO: Use windows::Win32::UI::WindowsAndMessaging::OpenClipboard
        Err(PlatformError::Clipboard("Windows clipboard not implemented".into()))
    }

    fn write_text(&self, _text: &str) -> PlatformResult<()> {
        Err(PlatformError::Clipboard("Windows clipboard not implemented".into()))
    }
}

/// File dialog using IFileOpenDialog/IFileSaveDialog
pub struct WindowsFileDialog;

impl WindowsFileDialog {
    pub fn new() -> PlatformResult<Self> {
        Ok(Self)
    }
}

impl FileDialog for WindowsFileDialog {
    fn open_file(&self, _options: FileDialogOptions) -> PlatformResult<FileDialogResult> {
        Err(PlatformError::FileDialog("Windows file dialog not implemented".into()))
    }

    fn save_file(&self, _options: FileDialogOptions) -> PlatformResult<FileDialogResult> {
        Err(PlatformError::FileDialog("Windows file dialog not implemented".into()))
    }

    fn select_folder(&self, _options: FileDialogOptions) -> PlatformResult<FileDialogResult> {
        Err(PlatformError::FileDialog("Windows file dialog not implemented".into()))
    }
}

/// Notifications using Toast notifications
pub struct WindowsNotificationProvider;

impl WindowsNotificationProvider {
    pub fn new() -> PlatformResult<Self> {
        Ok(Self)
    }
}

impl NotificationProvider for WindowsNotificationProvider {
    fn send(&self, _notification: Notification) -> PlatformResult<()> {
        Err(PlatformError::Notification("Windows notifications not implemented".into()))
    }

    fn capabilities(&self) -> crate::notification::NotificationCapabilities {
        crate::notification::NotificationCapabilities::default()
    }
}

// Factory functions
pub fn create_clipboard() -> PlatformResult<Box<dyn ClipboardProvider>> {
    Ok(Box::new(WindowsClipboard::new()?))
}

pub fn create_file_dialog() -> PlatformResult<Box<dyn FileDialog>> {
    Ok(Box::new(WindowsFileDialog::new()?))
}

pub fn create_notification_provider() -> PlatformResult<Box<dyn NotificationProvider>> {
    Ok(Box::new(WindowsNotificationProvider::new()?))
}