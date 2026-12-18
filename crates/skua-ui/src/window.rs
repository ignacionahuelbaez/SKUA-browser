//! Window management for SKUA Browser
//!
//! Handles creation and management of native windows using winit.

use std::collections::HashMap;
use std::sync::Arc;
use parking_lot::RwLock;
use uuid::Uuid;
use winit::event_loop::{EventLoop, EventLoopWindowTarget};
use winit::window::WindowId;
use raw_window_handle::HasWindowHandle;
use tracing::{debug, info, warn};

use crate::{UiError, UiResult};
use skua_platform::{Window, WindowAttributes, WindowBuilder, create_winit_window};

/// Manages multiple browser windows
pub struct WindowManager {
    event_loop: Option<EventLoop<()>>,
    windows: RwLock<HashMap<WindowId, Arc<dyn Window>>>,
    window_states: RwLock<HashMap<WindowId, WindowState>>,
    next_window_id: RwLock<u32>,
}

/// Per-window state
#[derive(Debug, Clone)]
pub struct WindowState {
    pub id: WindowId,
    pub title: String,
    pub width: u32,
    pub height: u32,
    pub maximized: bool,
    pub fullscreen: bool,
    pub focused: bool,
}

impl WindowManager {
    /// Create a new window manager
    pub fn new() -> UiResult<Self> {
        let event_loop = EventLoop::new().map_err(|e| UiError::EventLoop(e.to_string()))?;

        Ok(Self {
            event_loop: Some(event_loop),
            windows: RwLock::new(HashMap::new()),
            window_states: RwLock::new(HashMap::new()),
            next_window_id: RwLock::new(1),
        })
    }

    /// Create a new browser window
    pub fn create_window(&self, attributes: WindowAttributes) -> UiResult<WindowId> {
        let event_loop = self.event_loop.as_ref()
            .ok_or_else(|| UiError::EventLoop("Event loop not available".into()))?;

        let window = create_winit_window(event_loop, attributes.clone())
            .map_err(|e| UiError::WindowCreation(e.to_string()))?;

        let window_id = window.id();
        let window_arc: Arc<dyn Window> = Arc::new(window);

        let state = WindowState {
            id: window_id,
            title: attributes.title.clone(),
            width: attributes.width,
            height: attributes.height,
            maximized: attributes.maximized,
            fullscreen: attributes.fullscreen,
            focused: true,
        };

        self.windows.write().insert(window_id, window_arc);
        self.window_states.write().insert(window_id, state);

        debug!("Created window: {}", window_id);
        Ok(window_id)
    }

    /// Get a window by ID
    pub fn get_window(&self, window_id: WindowId) -> Option<Arc<dyn Window>> {
        self.windows.read().get(&window_id).cloned()
    }

    /// Get all window IDs
    pub fn window_ids(&self) -> Vec<WindowId> {
        self.windows.read().keys().cloned().collect()
    }

    /// Get window state
    pub fn get_state(&self, window_id: WindowId) -> Option<WindowState> {
        self.window_states.read().get(&window_id).cloned()
    }

    /// Update window state (called from event loop)
    pub fn update_state(&self, window_id: WindowId, state: WindowState) {
        self.window_states.write().insert(window_id, state);
    }

    /// Close a window
    pub fn close_window(&self, window_id: WindowId) -> bool {
        let removed = self.windows.write().remove(&window_id).is_some();
        self.window_states.write().remove(&window_id);
        if removed {
            debug!("Closed window: {}", window_id);
        }
        removed
    }

    /// Get window handle for Servo WebView
    pub fn get_window_handle(&self, window_id: WindowId) -> UiResult<Box<dyn HasWindowHandle>> {
        let window = self.get_window(window_id)
            .ok_or_else(|| UiError::WindowCreation("Window not found".into()))?;

        // Convert to HasWindowHandle
        // This requires the window to implement HasWindowHandle
        // Our WinitWindowWrapper already does via window_handle() method
        Ok(Box::new(WindowHandleWrapper { window }))
    }

    /// Run the event loop with a callback
    pub fn run<F>(&mut self, mut callback: F) -> UiResult<()>
    where
        F: FnMut(&EventLoopWindowTarget<()>, &mut WindowManager) + 'static,
    {
        let event_loop = self.event_loop.take()
            .ok_or_else(|| UiError::EventLoop("Event loop already taken".into()))?;

        info!("Starting UI event loop");

        event_loop.run(move |event, target| {
            callback(target, self);
        }).map_err(|e| UiError::EventLoop(e.to_string()))
    }
}

/// Wrapper to make our Window implement HasWindowHandle
struct WindowHandleWrapper {
    window: Arc<dyn Window>,
}

impl HasWindowHandle for WindowHandleWrapper {
    fn window_handle(&self) -> Result<raw_window_handle::WindowHandle<'_>, raw_window_handle::HandleError> {
        self.window.window_handle()
    }
}

impl Default for WindowManager {
    fn default() -> Self {
        Self::new().expect("Failed to create window manager")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_window_manager_creation() {
        let manager = WindowManager::new();
        assert!(manager.is_ok());
    }

    #[test]
    fn test_window_state() {
        let state = WindowState {
            id: WindowId::dummy(),
            title: "Test".into(),
            width: 800,
            height: 600,
            maximized: false,
            fullscreen: false,
            focused: true,
        };
        assert_eq!(state.width, 800);
    }
}