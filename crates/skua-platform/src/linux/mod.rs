//! Linux platform implementation

use crate::{PlatformResult, PlatformError, Window, WindowAttributes, ClipboardProvider, FileDialog, FileDialogOptions, FileDialogResult, NotificationProvider, Notification};

/// Initialize Linux platform (GTK, etc.)
pub fn initialize() -> PlatformResult<()> {
    // GTK initialization happens automatically when needed
    tracing::info!("Linux platform initialized");
    Ok(())
}

/// Create a window using winit
pub fn create_window(attributes: WindowAttributes) -> PlatformResult<Box<dyn Window>> {
    // This needs an event loop - in practice, the UI crate creates the window
    Err(PlatformError::WindowCreation(
        "Use axis-ui crate to create windows from event loop".into()
    ))
}

/// Create window from event loop (called by axis-ui)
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

/// Clipboard implementation using GTK4 or x11/wayland
pub struct LinuxClipboard {
    #[cfg(feature = "gtk4")]
    clipboard: Option<gtk4::gdk::Clipboard>,
    #[cfg(not(feature = "gtk4"))]
    _dummy: (),
}

impl LinuxClipboard {
    pub fn new() -> PlatformResult<Self> {
        #[cfg(feature = "gtk4")]
        {
            // Initialize GTK if not already
            if gtk4::init().is_err() {
                // GTK might already be initialized
            }
            let display = gtk4::gdk::Display::default()
                .ok_or_else(|| PlatformError::Clipboard("No default display".into()))?;
            let clipboard = display.clipboard();
            Ok(Self { clipboard: Some(clipboard) })
        }

        #[cfg(not(feature = "gtk4"))]
        {
            // Fallback: use x11/wayland via clipboard crate
            Ok(Self { _dummy: () })
        }
    }
}

impl ClipboardProvider for LinuxClipboard {
    fn read_text(&self) -> PlatformResult<String> {
        #[cfg(feature = "gtk4")]
        {
            if let Some(clipboard) = &self.clipboard {
                // GTK4 clipboard is async, we need to handle this differently
                // For now, return a placeholder
                return Ok(String::new());
            }
        }

        // Fallback using arboard crate (if available) or x11-clipboard
        Err(PlatformError::Clipboard("Clipboard read not fully implemented".into()))
    }

    fn write_text(&self, text: &str) -> PlatformResult<()> {
        #[cfg(feature = "gtk4")]
        {
            if let Some(clipboard) = &self.clipboard {
                clipboard.set_text(text);
                return Ok(());
            }
        }

        Err(PlatformError::Clipboard("Clipboard write not fully implemented".into()))
    }
}

/// File dialog implementation using GTK4 or portal
pub struct LinuxFileDialog;

impl LinuxFileDialog {
    pub fn new() -> PlatformResult<Self> {
        Ok(Self)
    }
}

impl FileDialog for LinuxFileDialog {
    fn open_file(&self, _options: FileDialogOptions) -> PlatformResult<FileDialogResult> {
        // TODO: Implement using GTK4 FileChooserNative or xdg-desktop-portal
        Err(PlatformError::FileDialog("File dialog not fully implemented".into()))
    }

    fn save_file(&self, _options: FileDialogOptions) -> PlatformResult<FileDialogResult> {
        Err(PlatformError::FileDialog("File dialog not fully implemented".into()))
    }

    fn select_folder(&self, _options: FileDialogOptions) -> PlatformResult<FileDialogResult> {
        Err(PlatformError::FileDialog("File dialog not fully implemented".into()))
    }
}

/// Notification implementation using libnotify or dbus
pub struct LinuxNotificationProvider;

impl LinuxNotificationProvider {
    pub fn new() -> PlatformResult<Self> {
        Ok(Self)
    }
}

impl NotificationProvider for LinuxNotificationProvider {
    fn send(&self, _notification: Notification) -> PlatformResult<()> {
        // TODO: Implement using libnotify or dbus
        Err(PlatformError::Notification("Notifications not fully implemented".into()))
    }

    fn capabilities(&self) -> crate::notification::NotificationCapabilities {
        crate::notification::NotificationCapabilities::default()
    }
}

// Factory functions
pub fn create_clipboard() -> PlatformResult<Box<dyn ClipboardProvider>> {
    Ok(Box::new(LinuxClipboard::new()?))
}

pub fn create_file_dialog() -> PlatformResult<Box<dyn FileDialog>> {
    Ok(Box::new(LinuxFileDialog::new()?))
}

pub fn create_notification_provider() -> PlatformResult<Box<dyn NotificationProvider>> {
    Ok(Box::new(LinuxNotificationProvider::new()?))
}