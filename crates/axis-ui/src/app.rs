//! Main application - event loop and integration

use std::sync::Arc;
use std::time::Duration;
use tokio::sync::mpsc;
use egui::{Context, ViewportBuilder};
use winit::event_loop::{EventLoop, ControlFlow};
use tracing::{info, debug, error};

use crate::{UiError, UiResult, Chrome, Theme, WindowManager};
use axis_core::{Browser, BrowserBuilder};
use axis_servo::{initialize_servo, WebViewFactory, ServoWebView, WebViewConfig};
use axis_platform::initialize as platform_initialize;

/// Main application state
pub struct AxisApp {
    browser: Arc<Browser>,
    theme: Arc<Theme>,
    chrome: Chrome,
    window_manager: WindowManager,
    // Channels for async communication
    ui_tx: mpsc::UnboundedSender<UiCommand>,
    ui_rx: mpsc::UnboundedReceiver<UiCommand>,
    // Servo WebView factory
    webview_factory: Arc<dyn WebViewFactory>,
    // Running state
    running: bool,
}

/// UI commands from async tasks
#[derive(Debug)]
pub enum UiCommand {
    UpdateTabTitle(TabId, String),
    UpdateTabUrl(TabId, url::Url),
    UpdateTabLoading(TabId, bool),
    UpdateTabFavicon(TabId, String),
    UpdateNavigationState(TabId, bool, bool),
    ConsoleMessage(axis_servo::webview::ConsoleMessage),
    RequestRedraw,
    Quit,
}

type TabId = uuid::Uuid;

impl AxisApp {
    /// Create a new application instance
    pub fn new() -> UiResult<Self> {
        info!("Creating SKUA Browser application");

        // Initialize platform
        platform_initialize()?;

        // Initialize Servo
        initialize_servo()?;

        // Create browser core
        let browser = Arc::new(Browser::builder().build()?);

        // Create theme
        let theme = Arc::new(Theme::new());

        // Create chrome
        let chrome = Chrome::new(browser.clone(), theme.clone());

        // Create window manager
        let window_manager = WindowManager::new()?;

        // Create WebView factory
        let default_config = WebViewConfig {
            enable_javascript: true,
            enable_webgl: true,
            enable_wasm: true,
            default_zoom: 1.0,
            ..Default::default()
        };
        let webview_factory = Arc::new(WebViewFactory::new(default_config));

        // Create command channel
        let (ui_tx, ui_rx) = mpsc::unbounded_channel();

        Ok(Self {
            browser,
            theme,
            chrome,
            window_manager,
            ui_tx,
            ui_rx,
            webview_factory,
            running: true,
        })
    }

    /// Get the UI command sender for async tasks
    pub fn ui_sender(&self) -> mpsc::UnboundedSender<UiCommand> {
        self.ui_tx.clone()
    }

    /// Run the main event loop
    pub async fn run(mut self) -> UiResult<()> {
        info!("Starting main event loop");

        // Create initial window
        let window_id = self.create_main_window()?;

        // Initialize browser with WebView factory
        self.browser.initialize(self.webview_factory.clone())?;

        // Create initial tab
        let tab_id = self.browser.new_tab_active(None, false);
        debug!("Created initial tab: {}", tab_id);

        // Create WebView for the tab
        let window = self.window_manager.get_window(window_id)
            .ok_or_else(|| UiError::WindowCreation("Main window not found".into()))?;

        let window_handle = self.window_manager.get_window_handle(window_id)?;
        let _webview = self.webview_factory.create_webview(window_handle.as_ref(), false)?;

        // Set up WebView callbacks
        self.setup_webview_callbacks(tab_id);

        // Run event loop
        self.run_event_loop().await
    }

    fn create_main_window(&self) -> UiResult<winit::window::WindowId> {
        let attrs = axis_platform::WindowAttributes {
            title: "SKUA Browser".into(),
            width: 1280,
            height: 720,
            min_width: Some(800),
            min_height: Some(600),
            resizable: true,
            maximized: false,
            fullscreen: false,
            visible: true,
            transparent: false,
            decorations: true,
            icon: None,
        };

        self.window_manager.create_window(attrs)
    }

    fn setup_webview_callbacks(&self, tab_id: TabId) {
        let ui_tx = self.ui_tx.clone();
        let browser = self.browser.clone();

        // This would be called when we have a real WebView
        // For now, set up tab callbacks
        if let Some(tab) = browser.get_tab(tab_id) {
            let ui_tx_clone = ui_tx.clone();
            tab.on_state_change(move |state| {
                let _ = ui_tx_clone.send(UiCommand::UpdateTabTitle(state.id.0, state.title.clone()));
                let _ = ui_tx_clone.send(UiCommand::UpdateTabLoading(state.id.0, state.loading));
                if let Some(url) = state.url.clone() {
                    let _ = ui_tx_clone.send(UiCommand::UpdateTabUrl(state.id.0, url));
                }
                let _ = ui_tx_clone.send(UiCommand::UpdateNavigationState(
                    state.id.0, state.can_go_back, state.can_go_forward
                ));
            });
        }
    }

    async fn run_event_loop(mut self) -> UiResult<()> {
        // Take the event loop
        let mut window_manager = self.window_manager;

        // Create egui context
        let ctx = Context::default();

        // Configure viewport
        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(1280.0, 720.0)));

        // Apply theme
        self.theme.apply(&ctx);
        ctx.set_fonts(self.theme.font_definitions());

        // Event loop run
        window_manager.run(move |event_loop_target, wm| {
            // Handle winit events
            // In a real implementation, this would use EventLoop::run_app with a custom App

            // For now, this is a simplified structure
            // The actual implementation would need to properly integrate winit + egui
        })?;

        Ok(())
    }

    /// Handle a single frame
    fn handle_frame(&mut self, ctx: &Context) {
        // Process UI commands
        while let Ok(cmd) = self.ui_rx.try_recv() {
            self.handle_ui_command(cmd);
        }

        // Handle keyboard shortcuts
        crate::chrome::handle_shortcuts(ctx, &self.browser);

        // Render chrome
        self.chrome.ui(ctx);

        // Render web content area (placeholder)
        self.render_web_content(ctx);
    }

    fn handle_ui_command(&mut self, cmd: UiCommand) {
        match cmd {
            UiCommand::UpdateTabTitle(tab_id, title) => {
                if let Some(tab) = self.browser.get_tab(TabId(tab_id)) {
                    tab.set_title(title);
                }
            }
            UiCommand::UpdateTabUrl(tab_id, url) => {
                // URL updates handled by tab navigation
            }
            UiCommand::UpdateTabLoading(tab_id, loading) => {
                if let Some(tab) = self.browser.get_tab(TabId(tab_id)) {
                    tab.set_loading(loading);
                }
            }
            UiCommand::UpdateTabFavicon(tab_id, favicon) => {
                if let Some(tab) = self.browser.get_tab(TabId(tab_id)) {
                    tab.set_favicon(favicon);
                }
            }
            UiCommand::UpdateNavigationState(tab_id, can_back, can_forward) => {
                if let Some(tab) = self.browser.get_tab(TabId(tab_id)) {
                    tab.set_navigation_state(can_back, can_forward);
                }
            }
            UiCommand::ConsoleMessage(msg) => {
                debug!("Console: {:?} - {}", msg.level, msg.message);
            }
            UiCommand::RequestRedraw => {
                // Request repaint
            }
            UiCommand::Quit => {
                self.running = false;
            }
        }
    }

    fn render_web_content(&self, ctx: &Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            // This is where the Servo WebView content would be rendered
            // For now, show a placeholder
            ui.vertical_centered(|ui| {
                ui.add_space(100.0);
                ui.label(
                    egui::RichText::new("SKUA Browser")
                        .size(32.0)
                        .strong()
                );
                ui.add_space(16.0);
                ui.label(
                    egui::RichText::new("Servo WebView integration pending")
                        .size(16.0)
                        .color(ui.visuals().weak_text_color())
                );
                ui.add_space(32.0);

                // Show active tab info
                if let Some(tab) = self.browser.active_tab() {
                    let state = tab.state();
                    ui.label(format!("Tab: {}", state.title));
                    if let Some(url) = &state.url {
                        ui.label(format!("URL: {}", url));
                    }
                    ui.label(format!("Loading: {}", state.loading));
                }
            });
        });
    }
}

/// WebView factory implementation for UI
mod webview_factory_impl {
    use super::*;

    // This would be the actual implementation
    // For now, we use the one from axis-servo
}

impl Default for AxisApp {
    fn default() -> Self {
        Self::new().expect("Failed to create AxisApp")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_app_creation() {
        let app = AxisApp::new();
        assert!(app.is_ok());
    }
}