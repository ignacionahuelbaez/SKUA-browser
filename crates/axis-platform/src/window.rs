//! Window abstraction and traits

use std::fmt::Debug;
use raw_window_handle::{HasWindowHandle, WindowHandle as RawWindowHandle};
use winit::window::{Window as WinitWindow, WindowAttributes as WinitWindowAttributes, WindowId};
use crate::error::{PlatformError, PlatformResult};

/// Window handle type (platform-agnostic)
pub type WindowHandle = RawWindowHandle<'static>;

/// Window attributes for creation
#[derive(Debug, Clone)]
pub struct WindowAttributes {
    pub title: String,
    pub width: u32,
    pub height: u32,
    pub min_width: Option<u32>,
    pub min_height: Option<u32>,
    pub max_width: Option<u32>,
    pub max_height: Option<u32>,
    pub resizable: bool,
    pub maximized: bool,
    pub fullscreen: bool,
    pub visible: bool,
    pub transparent: bool,
    pub decorations: bool,
    pub icon: Option<Vec<u8>>, // RGBA bytes
}

impl Default for WindowAttributes {
    fn default() -> Self {
        Self {
            title: "SKUA Browser".into(),
            width: 1280,
            height: 720,
            min_width: Some(400),
            min_height: Some(300),
            max_width: None,
            max_height: None,
            resizable: true,
            maximized: false,
            fullscreen: false,
            visible: true,
            transparent: false,
            decorations: true,
            icon: None,
        }
    }
}

impl From<WindowAttributes> for WinitWindowAttributes {
    fn from(attrs: WindowAttributes) -> Self {
        let mut builder = WinitWindowAttributes::default()
            .with_title(attrs.title)
            .with_inner_size(winit::dpi::LogicalSize::new(attrs.width, attrs.height))
            .with_resizable(attrs.resizable)
            .with_maximized(attrs.maximized)
            .with_visible(attrs.visible)
            .with_transparent(attrs.transparent)
            .with_decorations(attrs.decorations);

        if let Some(w) = attrs.min_width {
            builder = builder.with_min_inner_size(winit::dpi::LogicalSize::new(w, attrs.min_height.unwrap_or(0)));
        }
        if let Some(h) = attrs.min_height {
            builder = builder.with_min_inner_size(winit::dpi::LogicalSize::new(attrs.min_width.unwrap_or(0), h));
        }
        if let Some(w) = attrs.max_width {
            builder = builder.with_max_inner_size(winit::dpi::LogicalSize::new(w, attrs.max_height.unwrap_or(0)));
        }
        if let Some(h) = attrs.max_height {
            builder = builder.with_max_inner_size(winit::dpi::LogicalSize::new(attrs.max_width.unwrap_or(0), h));
        }

        // Icon handling would go here
        // if let Some(icon_bytes) = attrs.icon { ... }

        builder
    }
}

/// Window events
#[derive(Debug, Clone)]
pub enum WindowEvent {
    Resized { width: u32, height: u32 },
    ScaleFactorChanged { scale_factor: f64 },
    Moved { x: i32, y: i32 },
    CloseRequested,
    Destroyed,
    Focused(bool),
    KeyboardInput { event: KeyEvent },
    CursorMoved { x: f64, y: f64 },
    CursorEntered,
    CursorLeft,
    MouseInput { button: MouseButton, state: ElementState },
    MouseWheel { delta: MouseScrollDelta },
    Touch(touch::Touch),
    ThemeChanged(Theme),
    RedrawRequested,
}

/// Keyboard event
#[derive(Debug, Clone)]
pub struct KeyEvent {
    pub physical_key: PhysicalKey,
    pub logical_key: Key,
    pub text: Option<String>,
    pub state: ElementState,
    pub repeat: bool,
    pub modifiers: Modifiers,
}

/// Physical key (hardware key)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PhysicalKey {
    Code(KeyCode),
    Unidentified(u32),
}

/// Logical key (character produced)
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Key {
    Character(String),
    Unidentified(String),
    // Named keys
    Escape,
    Tab,
    Enter,
    Space,
    Backspace,
    Delete,
    Insert,
    Home,
    End,
    PageUp,
    PageDown,
    ArrowUp,
    ArrowDown,
    ArrowLeft,
    ArrowRight,
    F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12,
    // Modifiers
    Shift,
    Control,
    Alt,
    Super,
    Meta,
    CapsLock,
    NumLock,
    ScrollLock,
}

/// Key codes (USB HID usage IDs)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum KeyCode {
    // Letters
    KeyA, KeyB, KeyC, KeyD, KeyE, KeyF, KeyG, KeyH, KeyI, KeyJ, KeyK, KeyL, KeyM,
    KeyN, KeyO, KeyP, KeyQ, KeyR, KeyS, KeyT, KeyU, KeyV, KeyW, KeyX, KeyY, KeyZ,
    // Digits
    Digit0, Digit1, Digit2, Digit3, Digit4, Digit5, Digit6, Digit7, Digit8, Digit9,
    // Function keys
    F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12,
    // ... (add more as needed)
}

/// Element state (pressed/released)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ElementState {
    Pressed,
    Released,
}

/// Keyboard modifiers
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Modifiers {
    pub shift: bool,
    pub control: bool,
    pub alt: bool,
    pub super_key: bool,
    pub meta: bool,
}

/// Mouse buttons
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
    Back,
    Forward,
    Other(u16),
}

/// Mouse scroll delta
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MouseScrollDelta {
    LineDelta(f32, f32),
    PixelDelta(f64, f64),
}

/// Touch events
pub mod touch {
    use std::fmt::Debug;

    #[derive(Debug, Clone)]
    pub struct Touch {
        pub id: u64,
        pub phase: TouchPhase,
        pub location: (f64, f64),
        pub force: Option<f64>,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum TouchPhase {
        Started,
        Moved,
        Ended,
        Cancelled,
    }
}

/// Theme
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Theme {
    Light,
    Dark,
}

/// Window trait - platform-agnostic window interface
pub trait Window: Send + Sync + Debug {
    /// Get window ID
    fn id(&self) -> WindowId;

    /// Get raw window handle for graphics APIs
    fn window_handle(&self) -> PlatformResult<WindowHandle>;

    /// Get window title
    fn title(&self) -> String;

    /// Set window title
    fn set_title(&self, title: &str);

    /// Get inner size (client area)
    fn inner_size(&self) -> (u32, u32);

    /// Set inner size
    fn set_inner_size(&self, width: u32, height: u32);

    /// Get outer size (including decorations)
    fn outer_size(&self) -> (u32, u32);

    /// Get position on screen
    fn position(&self) -> (i32, i32);

    /// Set position
    fn set_position(&self, x: i32, y: i32);

    /// Check if visible
    fn is_visible(&self) -> bool;

    /// Show/hide window
    fn set_visible(&self, visible: bool);

    /// Check if minimized
    fn is_minimized(&self) -> bool;

    /// Minimize window
    fn set_minimized(&self, minimized: bool);

    /// Check if maximized
    fn is_maximized(&self) -> bool;

    /// Maximize window
    fn set_maximized(&self, maximized: bool);

    /// Check if fullscreen
    fn is_fullscreen(&self) -> bool;

    /// Set fullscreen
    fn set_fullscreen(&self, fullscreen: bool);

    /// Check if resizable
    fn is_resizable(&self) -> bool;

    /// Set resizable
    fn set_resizable(&self, resizable: bool);

    /// Get scale factor (DPI)
    fn scale_factor(&self) -> f64;

    /// Request redraw
    fn request_redraw(&self);

    /// Set cursor icon
    fn set_cursor(&self, cursor: CursorIcon);

    /// Set cursor grab mode
    fn set_cursor_grab(&self, grab: CursorGrabMode) -> PlatformResult<()>;

    /// Set cursor visibility
    fn set_cursor_visible(&self, visible: bool);

    /// Drag window (for custom title bars)
    fn drag_window(&self) -> PlatformResult<()>;

    /// Show window menu (context menu at position)
    fn show_window_menu(&self, x: i32, y: i32);

    /// Close window
    fn close(&self);

    /// Get winit window reference (for advanced usage)
    fn winit_window(&self) -> &WinitWindow;
}

/// Cursor icons
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CursorIcon {
    Default,
    Crosshair,
    Hand,
    Arrow,
    Move,
    Text,
    Wait,
    Help,
    Progress,
    NotAllowed,
    ContextMenu,
    Cell,
    VerticalText,
    Alias,
    Copy,
    NoDrop,
    Grab,
    Grabbing,
    AllScroll,
    ZoomIn,
    ZoomOut,
    EResize,
    NResize,
    NeResize,
    NwResize,
    SResize,
    SeResize,
    SwResize,
    WResize,
    EwResize,
    NsResize,
    NeswResize,
    NwseResize,
    ColResize,
    RowResize,
}

/// Cursor grab mode
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CursorGrabMode {
    None,
    Confined,
    Locked,
}

/// Window builder for fluent construction
pub struct WindowBuilder {
    attributes: WindowAttributes,
    event_handler: Option<Box<dyn Fn(WindowEvent) + Send + Sync>>,
}

impl WindowBuilder {
    pub fn new() -> Self {
        Self {
            attributes: WindowAttributes::default(),
            event_handler: None,
        }
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.attributes.title = title.into();
        self
    }

    pub fn size(mut self, width: u32, height: u32) -> Self {
        self.attributes.width = width;
        self.attributes.height = height;
        self
    }

    pub fn min_size(mut self, width: u32, height: u32) -> Self {
        self.attributes.min_width = Some(width);
        self.attributes.min_height = Some(height);
        self
    }

    pub fn max_size(mut self, width: u32, height: u32) -> Self {
        self.attributes.max_width = Some(width);
        self.attributes.max_height = Some(height);
        self
    }

    pub fn resizable(mut self, resizable: bool) -> Self {
        self.attributes.resizable = resizable;
        self
    }

    pub fn maximized(mut self, maximized: bool) -> Self {
        self.attributes.maximized = maximized;
        self
    }

    pub fn fullscreen(mut self, fullscreen: bool) -> Self {
        self.attributes.fullscreen = fullscreen;
        self
    }

    pub fn visible(mut self, visible: bool) -> Self {
        self.attributes.visible = visible;
        self
    }

    pub fn transparent(mut self, transparent: bool) -> Self {
        self.attributes.transparent = transparent;
        self
    }

    pub fn decorations(mut self, decorations: bool) -> Self {
        self.attributes.decorations = decorations;
        self
    }

    pub fn icon(mut self, icon_rgba: Vec<u8>) -> Self {
        self.attributes.icon = Some(icon_rgba);
        self
    }

    pub fn event_handler<F>(mut self, handler: F) -> Self
    where
        F: Fn(WindowEvent) + Send + Sync + 'static,
    {
        self.event_handler = Some(Box::new(handler));
        self
    }

    pub fn build(self, event_loop: &winit::event_loop::ActiveEventLoop) -> PlatformResult<Box<dyn Window>> {
        create_window(event_loop, self.attributes)
    }
}

impl Default for WindowBuilder {
    fn default() -> Self {
        Self::new()
    }
}

/// Platform-agnostic window creation (uses winit backend)
pub fn create_window(
    event_loop: &winit::event_loop::ActiveEventLoop,
    attributes: WindowAttributes,
) -> PlatformResult<Box<dyn Window>> {
    // Platform-specific overrides can be in linux/macos/windows modules
    #[cfg(target_os = "linux")]
    {
        return crate::linux::create_winit_window(event_loop, attributes);
    }
    #[cfg(target_os = "macos")]
    {
        return crate::macos::create_winit_window(event_loop, attributes);
    }
    #[cfg(target_os = "windows")]
    {
        return crate::windows::create_winit_window(event_loop, attributes);
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        return winit_backend::create_winit_window(event_loop, attributes);
    }
}

/// Winit backend implementation
pub mod winit_backend {
    use super::*;
    use std::sync::Arc;
    use winit::event_loop::ActiveEventLoop;

    pub struct WinitWindowWrapper {
        window: Arc<WinitWindow>,
        event_handler: Option<Box<dyn Fn(WindowEvent) + Send + Sync>>,
    }

    impl std::fmt::Debug for WinitWindowWrapper {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.debug_struct("WinitWindowWrapper")
                .field("window", &self.window)
                .field("event_handler", &"<function>")
                .finish()
        }
    }

    impl WinitWindowWrapper {
        pub fn new(window: WinitWindow, event_handler: Option<Box<dyn Fn(WindowEvent) + Send + Sync>>) -> Self {
            Self {
                window: Arc::new(window),
                event_handler,
            }
        }
    }

    impl Window for WinitWindowWrapper {
        fn id(&self) -> WindowId {
            self.window.id()
        }

        fn window_handle(&self) -> PlatformResult<WindowHandle> {
            // window_handle() returns a handle with lifetime tied to &self
            // We need to convert it to a 'static handle for our type alias
            let handle = self.window.window_handle()
                .map_err(|e| PlatformError::WindowCreation(e.to_string()))?;
            // The raw window handle can be safely converted to 'static since the window lives as long as the app
            Ok(unsafe { std::mem::transmute::<raw_window_handle::WindowHandle<'_>, RawWindowHandle<'static>>(handle) })
        }

        fn title(&self) -> String {
            self.window.title()
        }

        fn set_title(&self, title: &str) {
            self.window.set_title(title);
        }

        fn inner_size(&self) -> (u32, u32) {
            let size = self.window.inner_size();
            (size.width, size.height)
        }

        fn set_inner_size(&self, width: u32, height: u32) {
            self.window.request_inner_size(winit::dpi::LogicalSize::new(width, height));
        }

        fn outer_size(&self) -> (u32, u32) {
            let size = self.window.outer_size();
            (size.width, size.height)
        }

        fn position(&self) -> (i32, i32) {
            let pos = self.window.outer_position().unwrap_or_default();
            (pos.x, pos.y)
        }

        fn set_position(&self, x: i32, y: i32) {
            self.window.set_outer_position(winit::dpi::LogicalPosition::new(x, y));
        }

        fn is_visible(&self) -> bool {
            self.window.is_visible().unwrap_or(false)
        }

        fn set_visible(&self, visible: bool) {
            self.window.set_visible(visible);
        }

        fn is_minimized(&self) -> bool {
            self.window.is_minimized().unwrap_or(false)
        }

        fn set_minimized(&self, minimized: bool) {
            self.window.set_minimized(minimized);
        }

        fn is_maximized(&self) -> bool {
            self.window.is_maximized()
        }

        fn set_maximized(&self, maximized: bool) {
            self.window.set_maximized(maximized);
        }

        fn is_fullscreen(&self) -> bool {
            self.window.fullscreen().is_some()
        }

        fn set_fullscreen(&self, fullscreen: bool) {
            if fullscreen {
                self.window.set_fullscreen(Some(winit::window::Fullscreen::Borderless(None)));
            } else {
                self.window.set_fullscreen(None);
            }
        }

        fn is_resizable(&self) -> bool {
            self.window.is_resizable()
        }

        fn set_resizable(&self, resizable: bool) {
            self.window.set_resizable(resizable);
        }

        fn scale_factor(&self) -> f64 {
            self.window.scale_factor()
        }

        fn request_redraw(&self) {
            self.window.request_redraw();
        }

        fn set_cursor(&self, cursor: CursorIcon) {
            let winit_cursor = match cursor {
                CursorIcon::Default => winit::window::CursorIcon::Default,
                CursorIcon::Crosshair => winit::window::CursorIcon::Crosshair,
                CursorIcon::Move => winit::window::CursorIcon::Move,
                CursorIcon::Text => winit::window::CursorIcon::Text,
                CursorIcon::Wait => winit::window::CursorIcon::Wait,
                CursorIcon::Help => winit::window::CursorIcon::Help,
                CursorIcon::Progress => winit::window::CursorIcon::Progress,
                CursorIcon::NotAllowed => winit::window::CursorIcon::NotAllowed,
                CursorIcon::Grab => winit::window::CursorIcon::Grab,
                CursorIcon::Grabbing => winit::window::CursorIcon::Grabbing,
                CursorIcon::AllScroll => winit::window::CursorIcon::AllScroll,
                CursorIcon::ZoomIn => winit::window::CursorIcon::ZoomIn,
                CursorIcon::ZoomOut => winit::window::CursorIcon::ZoomOut,
                CursorIcon::EResize => winit::window::CursorIcon::EResize,
                CursorIcon::NResize => winit::window::CursorIcon::NResize,
                CursorIcon::NeResize => winit::window::CursorIcon::NeResize,
                CursorIcon::NwResize => winit::window::CursorIcon::NwResize,
                CursorIcon::SResize => winit::window::CursorIcon::SResize,
                CursorIcon::SeResize => winit::window::CursorIcon::SeResize,
                CursorIcon::SwResize => winit::window::CursorIcon::SwResize,
                CursorIcon::WResize => winit::window::CursorIcon::WResize,
                _ => winit::window::CursorIcon::Default,
            };
            self.window.set_cursor(winit_cursor);
        }

        fn set_cursor_grab(&self, grab: CursorGrabMode) -> PlatformResult<()> {
            let winit_grab = match grab {
                CursorGrabMode::None => winit::window::CursorGrabMode::None,
                CursorGrabMode::Confined => winit::window::CursorGrabMode::Confined,
                CursorGrabMode::Locked => winit::window::CursorGrabMode::Locked,
            };
            self.window.set_cursor_grab(winit_grab).map_err(|e| PlatformError::WindowCreation(e.to_string()))
        }

        fn set_cursor_visible(&self, visible: bool) {
            self.window.set_cursor_visible(visible);
        }

        fn drag_window(&self) -> PlatformResult<()> {
            self.window.drag_window().map_err(|e| PlatformError::WindowCreation(e.to_string()))
        }

        fn show_window_menu(&self, x: i32, y: i32) {
            self.window.show_window_menu(winit::dpi::Position::Logical(winit::dpi::LogicalPosition::new(x as f64, y as f64)));
        }

        fn close(&self) {
            // In winit 0.30, close the window by setting it to not visible
            // The actual close is handled by the event loop
            self.window.set_visible(false);
        }

        fn winit_window(&self) -> &WinitWindow {
            &self.window
        }
    }

    pub fn create_winit_window(
        event_loop: &winit::event_loop::ActiveEventLoop,
        attributes: WindowAttributes,
    ) -> PlatformResult<Box<dyn Window>> {
        let winit_attrs: winit::window::WindowAttributes = attributes.into();
        let window = event_loop.create_window(winit_attrs)
            .map_err(|e| PlatformError::WindowCreation(e.to_string()))?;

        Ok(Box::new(WinitWindowWrapper::new(window, None)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_window_attributes_default() {
        let attrs = WindowAttributes::default();
        assert_eq!(attrs.width, 1280);
        assert_eq!(attrs.height, 720);
        assert!(attrs.resizable);
    }

    #[test]
    fn test_window_builder() {
        let builder = WindowBuilder::new()
            .title("Test")
            .size(800, 600)
            .resizable(false);
        assert_eq!(builder.attributes.title, "Test");
        assert_eq!(builder.attributes.width, 800);
        assert!(!builder.attributes.resizable);
    }

    #[test]
    fn test_cursor_icon_mapping() {
        // Just verify all variants exist
        let _ = CursorIcon::Default;
        let _ = CursorIcon::Hand;
        let _ = CursorIcon::Grab;
    }
}