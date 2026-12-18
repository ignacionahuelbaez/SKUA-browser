//! Servo Embedder implementation
//!
//! Implements the embedder traits required by Servo for handling
// browser-level events and providing platform services.

#[cfg(feature = "servo")]
mod servo_impl {
    use std::sync::Arc;
    use parking_lot::RwLock;
    use url::Url;
    use uuid::Uuid;
    use tracing::{debug, trace};
    use servo_webview::embedder_traits::*;

    use crate::error::ServoResult;

    /// Embedder configuration
    #[derive(Debug, Clone)]
    pub struct EmbedderConfig {
        pub webview_id: Uuid,
        pub enable_inspector: bool,
        pub inspector_port: Option<u16>,
    }

    impl Default for EmbedderConfig {
        fn default() -> Self {
            Self {
                webview_id: Uuid::new_v4(),
                enable_inspector: false,
                inspector_port: None,
            }
        }
    }

    /// Axis embedder - implements Servo's Embedder trait
    pub struct AxisEmbedder {
        config: EmbedderConfig,
        // State for handling embedder callbacks
        title: RwLock<String>,
        url: RwLock<Option<Url>>,
        loading: RwLock<bool>,
        can_go_back: RwLock<bool>,
        can_go_forward: RwLock<bool>,
        favicon: RwLock<Option<String>>,
        console_messages: RwLock<Vec<ConsoleMessage>>,
        // Callbacks for UI updates
        on_title_change: RwLock<Option<Box<dyn Fn(String) + Send + Sync>>>,
        on_url_change: RwLock<Option<Box<dyn Fn(Url) + Send + Sync>>>,
        on_loading_change: RwLock<Option<Box<dyn Fn(bool) + Send + Sync>>>,
        on_navigation_state_change: RwLock<Option<Box<dyn Fn(bool, bool) + Send + Sync>>>,
        on_favicon_change: RwLock<Option<Box<dyn Fn(String) + Send + Sync>>>,
        on_console_message: RwLock<Option<Box<dyn Fn(ConsoleMessage) + Send + Sync>>>,
    }

    /// Console message from Servo
    #[derive(Debug, Clone)]
    pub struct ConsoleMessage {
        pub level: ConsoleLevel,
        pub message: String,
        pub source: Option<String>,
        pub line: Option<u32>,
        pub column: Option<u32>,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum ConsoleLevel {
        Debug,
        Info,
        Warning,
        Error,
    }

    impl AxisEmbedder {
        pub fn new(webview_id: Uuid) -> Self {
            let config = EmbedderConfig {
                webview_id,
                ..Default::default()
            };
            Self {
                config,
                title: RwLock::new("New Tab".into()),
                url: RwLock::new(None),
                loading: RwLock::new(false),
                can_go_back: RwLock::new(false),
                can_go_forward: RwLock::new(false),
                favicon: RwLock::new(None),
                console_messages: RwLock::new(Vec::new()),
                on_title_change: RwLock::new(None),
                on_url_change: RwLock::new(None),
                on_loading_change: RwLock::new(None),
                on_navigation_state_change: RwLock::new(None),
                on_favicon_change: RwLock::new(None),
                on_console_message: RwLock::new(None),
            }
        }

        pub fn with_config(config: EmbedderConfig) -> Self {
            let webview_id = config.webview_id;
            let mut embedder = Self::new(webview_id);
            embedder.config = config;
            embedder
        }

        /// Get webview ID
        pub fn webview_id(&self) -> Uuid {
            self.config.webview_id
        }

        // State accessors
        pub fn title(&self) -> String {
            self.title.read().clone()
        }

        pub fn url(&self) -> Option<Url> {
            self.url.read().clone()
        }

        pub fn is_loading(&self) -> bool {
            *self.loading.read()
        }

        pub fn can_go_back(&self) -> bool {
            *self.can_go_back.read()
        }

        pub fn can_go_forward(&self) -> bool {
            *self.can_go_forward.read()
        }

        pub fn favicon(&self) -> Option<String> {
            self.favicon.read().clone()
        }

        pub fn console_messages(&self) -> Vec<ConsoleMessage> {
            self.console_messages.read().clone()
        }

        // Callback setters
        pub fn on_title_change<F>(&self, callback: F)
        where
            F: Fn(String) + Send + Sync + 'static,
        {
            *self.on_title_change.write() = Some(Box::new(callback));
        }

        pub fn on_url_change<F>(&self, callback: F)
        where
            F: Fn(Url) + Send + Sync + 'static,
        {
            *self.on_url_change.write() = Some(Box::new(callback));
        }

        pub fn on_loading_change<F>(&self, callback: F)
        where
            F: Fn(bool) + Send + Sync + 'static,
        {
            *self.on_loading_change.write() = Some(Box::new(callback));
        }

        pub fn on_navigation_state_change<F>(&self, callback: F)
        where
            F: Fn(bool, bool) + Send + Sync + 'static,
        {
            *self.on_navigation_state_change.write() = Some(Box::new(callback));
        }

        pub fn on_favicon_change<F>(&self, callback: F)
        where
            F: Fn(String) + Send + Sync + 'static,
        {
            *self.on_favicon_change.write() = Some(Box::new(callback));
        }

        pub fn on_console_message<F>(&self, callback: F)
        where
            F: Fn(ConsoleMessage) + Send + Sync + 'static,
        {
            *self.on_console_message.write() = Some(Box::new(callback));
        }

        // Internal methods called by Servo (via embedder traits)
        fn set_title_internal(&self, title: String) {
            *self.title.write() = title.clone();
            if let Some(cb) = &*self.on_title_change.read() {
                cb(title);
            }
        }

        fn set_url_internal(&self, url: Url) {
            *self.url.write() = Some(url.clone());
            if let Some(cb) = &*self.on_url_change.read() {
                cb(url);
            }
        }

        fn set_loading_internal(&self, loading: bool) {
            *self.loading.write() = loading;
            if let Some(cb) = &*self.on_loading_change.read() {
                cb(loading);
            }
        }

        fn set_navigation_state_internal(&self, can_go_back: bool, can_go_forward: bool) {
            *self.can_go_back.write() = can_go_back;
            *self.can_go_forward.write() = can_go_forward;
            if let Some(cb) = &*self.on_navigation_state_change.read() {
                cb(can_go_back, can_go_forward);
            }
        }

        fn set_favicon_internal(&self, favicon: String) {
            *self.favicon.write() = Some(favicon.clone());
            if let Some(cb) = &*self.on_favicon_change.read() {
                cb(favicon);
            }
        }

        fn add_console_message(&self, message: ConsoleMessage) {
            self.console_messages.write().push(message.clone());
            if let Some(cb) = &*self.on_console_message.read() {
                cb(message);
            }
        }
    }

    /// Implement Servo's Embedder trait
    impl Embedder for AxisEmbedder {
        fn get_window(&self) -> EmbedderWindow {
            EmbedderWindow::default()
        }

        fn get_clipboard(&self) -> Box<dyn Clipboard> {
            Box::new(AxisClipboard)
        }

        fn get_file_chooser(&self) -> Box<dyn FileChooser> {
            Box::new(AxisFileChooser)
        }

        fn get_network_delegate(&self) -> Box<dyn NetworkDelegate> {
            Box::new(AxisNetworkDelegate)
        }

        fn get_permission_delegate(&self) -> Box<dyn PermissionDelegate> {
            Box::new(AxisPermissionDelegate)
        }

        fn get_cookie_manager(&self) -> Box<dyn CookieManager> {
            Box::new(AxisCookieManager)
        }

        fn get_history_delegate(&self) -> Box<dyn HistoryDelegate> {
            Box::new(AxisHistoryDelegate)
        }

        fn get_favicon_delegate(&self) -> Box<dyn FaviconDelegate> {
            Box::new(AxisFaviconDelegate)
        }

        fn get_window_event_handler(&self) -> Box<dyn WindowEventHandler> {
            Box::new(AxisWindowEventHandler)
        }

        fn get_script_dialog_delegate(&self) -> Box<dyn ScriptDialogDelegate> {
            Box::new(AxisScriptDialogDelegate)
        }

        fn get_print_delegate(&self) -> Box<dyn PrintDelegate> {
            Box::new(AxisPrintDelegate)
        }

        fn get_find_delegate(&self) -> Box<dyn FindDelegate> {
            Box::new(AxisFindDelegate)
        }

        fn get_text_checker(&self) -> Box<dyn TextChecker> {
            Box::new(AxisTextChecker)
        }

        fn get_drag_delegate(&self) -> Box<dyn DragDelegate> {
            Box::new(AxisDragDelegate)
        }

        fn get_context_menu_delegate(&self) -> Box<dyn ContextMenuDelegate> {
            Box::new(AxisContextMenuDelegate)
        }

        fn get_media_delegate(&self) -> Box<dyn MediaDelegate> {
            Box::new(AxisMediaDelegate)
        }

        fn get_webauthn_delegate(&self) -> Box<dyn WebAuthnDelegate> {
            Box::new(AxisWebAuthnDelegate)
        }

        fn get_idle_delegate(&self) -> Box<dyn IdleDelegate> {
            Box::new(AxisIdleDelegate)
        }

        fn get_accessibility_delegate(&self) -> Box<dyn AccessibilityDelegate> {
            Box::new(AxisAccessibilityDelegate)
        }

        fn get_spell_check_delegate(&self) -> Box<dyn SpellCheckDelegate> {
            Box::new(AxisSpellCheckDelegate)
        }

        fn get_text_input_delegate(&self) -> Box<dyn TextInputDelegate> {
            Box::new(AxisTextInputDelegate)
        }

        fn get_touch_delegate(&self) -> Box<dyn TouchDelegate> {
            Box::new(AxisTouchDelegate)
        }

        fn get_gamepad_delegate(&self) -> Box<dyn GamepadDelegate> {
            Box::new(AxisGamepadDelegate)
        }

        fn get_vr_delegate(&self) -> Box<dyn VrDelegate> {
            Box::new(AxisVrDelegate)
        }

        fn get_presentation_delegate(&self) -> Box<dyn PresentationDelegate> {
            Box::new(AxisPresentationDelegate)
        }

        fn get_payment_delegate(&self) -> Box<dyn PaymentDelegate> {
            Box::new(AxisPaymentDelegate)
        }

        fn get_credential_delegate(&self) -> Box<dyn CredentialDelegate> {
            Box::new(AxisCredentialDelegate)
        }

        fn get_web_share_delegate(&self) -> Box<dyn WebShareDelegate> {
            Box::new(AxisWebShareDelegate)
        }

        fn get_clipboard_history_delegate(&self) -> Box<dyn ClipboardHistoryDelegate> {
            Box::new(AxisClipboardHistoryDelegate)
        }
    }

    // Stub implementations for all embedder traits
    struct AxisClipboard;
    impl Clipboard for AxisClipboard {
        fn read_text(&self) -> String { String::new() }
        fn write_text(&self, _text: &str) {}
        fn read_html(&self) -> String { String::new() }
        fn write_html(&self, _html: &str, _text: &str) {}
    }

    struct AxisFileChooser;
    impl FileChooser for AxisFileChooser {
        fn open_file(&self, _options: FileChooserOptions) -> Vec<String> { Vec::new() }
        fn save_file(&self, _options: FileChooserOptions) -> Option<String> { None }
        fn select_folder(&self, _options: FileChooserOptions) -> Option<String> { None }
    }

    struct AxisNetworkDelegate;
    impl NetworkDelegate for AxisNetworkDelegate {
        fn on_before_request(&self, _request: &mut NetworkRequest) -> NetworkResponse {
            NetworkResponse::Continue
        }
        fn on_headers_received(&self, _response: &mut NetworkResponse) {}
        fn on_completed(&self, _request: &NetworkRequest, _response: &NetworkResponse) {}
        fn on_error(&self, _request: &NetworkRequest, _error: &str) {}
    }

    struct AxisPermissionDelegate;
    impl PermissionDelegate for AxisPermissionDelegate {
        fn request_permission(&self, _origin: &str, _permission: PermissionType) -> PermissionResponse {
            PermissionResponse::Default
        }
    }

    struct AxisCookieManager;
    impl CookieManager for AxisCookieManager {
        fn get_cookies(&self, _url: &str) -> Vec<Cookie> { Vec::new() }
        fn set_cookie(&self, _url: &str, _cookie: Cookie) {}
        fn delete_cookie(&self, _url: &str, _name: &str) {}
        fn delete_all_cookies(&self) {}
    }

    struct AxisHistoryDelegate;
    impl HistoryDelegate for AxisHistoryDelegate {
        fn add_entry(&self, _url: &str, _title: &str) {}
        fn can_go_back(&self) -> bool { false }
        fn can_go_forward(&self) -> bool { false }
        fn go_back(&self) {}
        fn go_forward(&self) {}
    }

    struct AxisFaviconDelegate;
    impl FaviconDelegate for AxisFaviconDelegate {
        fn on_favicon_changed(&self, _url: &str) {}
    }

    struct AxisWindowEventHandler;
    impl WindowEventHandler for AxisWindowEventHandler {
        fn on_resize(&self, _width: u32, _height: u32) {}
        fn on_move(&self, _x: i32, _y: i32) {}
        fn on_focus(&self, _focused: bool) {}
        fn on_close(&self) -> bool { true }
    }

    struct AxisScriptDialogDelegate;
    impl ScriptDialogDelegate for AxisScriptDialogDelegate {
        fn alert(&self, _message: &str) {}
        fn confirm(&self, _message: &str) -> bool { false }
        fn prompt(&self, _message: &str, _default: &str) -> Option<String> { None }
    }

    struct AxisPrintDelegate;
    impl PrintDelegate for AxisPrintDelegate {
        fn print(&self, _options: PrintOptions) {}
    }

    struct AxisFindDelegate;
    impl FindDelegate for AxisFindDelegate {
        fn find(&self, _text: &str, _options: FindOptions) -> FindResult { FindResult::default() }
        fn stop_finding(&self, _action: StopFindAction) {}
    }

    struct AxisTextChecker;
    impl TextChecker for AxisTextChecker {
        fn check_spelling(&self, _text: &str) -> Vec<SpellCheckResult> { Vec::new() }
        fn get_suggestions(&self, _word: &str) -> Vec<String> { Vec::new() }
    }

    struct AxisDragDelegate;
    impl DragDelegate for AxisDragDelegate {
        fn on_drag_enter(&self, _data: DragData) -> DragOperation { DragOperation::None }
        fn on_drag_over(&self, _data: DragData) -> DragOperation { DragOperation::None }
        fn on_drag_leave(&self) {}
        fn on_drop(&self, _data: DragData) -> bool { false }
    }

    struct AxisContextMenuDelegate;
    impl ContextMenuDelegate for AxisContextMenuDelegate {
        fn show_context_menu(&self, _params: ContextMenuParams) {}
    }

    struct AxisMediaDelegate;
    impl MediaDelegate for AxisMediaDelegate {
        fn request_media_access(&self, _origin: &str, _audio: bool, _video: bool) -> MediaResponse {
            MediaResponse::Deny
        }
    }

    struct AxisWebAuthnDelegate;
    impl WebAuthnDelegate for AxisWebAuthnDelegate {
        fn create_credential(&self, _options: WebAuthnOptions) -> WebAuthnResult { WebAuthnResult::Error("Not implemented".into()) }
        fn get_credential(&self, _options: WebAuthnOptions) -> WebAuthnResult { WebAuthnResult::Error("Not implemented".into()) }
    }

    struct AxisIdleDelegate;
    impl IdleDelegate for AxisIdleDelegate {
        fn set_idle_state(&self, _idle: bool) {}
    }

    struct AxisAccessibilityDelegate;
    impl AccessibilityDelegate for AxisAccessibilityDelegate {
        fn on_accessibility_event(&self, _event: AccessibilityEvent) {}
    }

    struct AxisSpellCheckDelegate;
    impl SpellCheckDelegate for AxisSpellCheckDelegate {
        fn check_spelling(&self, _text: &str) -> Vec<SpellCheckResult> { Vec::new() }
    }

    struct AxisTextInputDelegate;
    impl TextInputDelegate for AxisTextInputDelegate {
        fn on_composition_start(&self) {}
        fn on_composition_update(&self, _text: &str) {}
        fn on_composition_end(&self) {}
    }

    struct AxisTouchDelegate;
    impl TouchDelegate for AxisTouchDelegate {
        fn on_touch_start(&self, _touches: Vec<TouchPoint>) {}
        fn on_touch_move(&self, _touches: Vec<TouchPoint>) {}
        fn on_touch_end(&self, _touches: Vec<TouchPoint>) {}
        fn on_touch_cancel(&self, _touches: Vec<TouchPoint>) {}
    }

    struct AxisGamepadDelegate;
    impl GamepadDelegate for AxisGamepadDelegate {
        fn on_gamepad_connected(&self, _gamepad: Gamepad) {}
        fn on_gamepad_disconnected(&self, _gamepad: Gamepad) {}
        fn on_gamepad_button(&self, _gamepad: Gamepad, _button: GamepadButton, _pressed: bool) {}
        fn on_gamepad_axis(&self, _gamepad: Gamepad, _axis: GamepadAxis, _value: f64) {}
    }

    struct AxisVrDelegate;
    impl VrDelegate for AxisVrDelegate {
        fn on_vr_display_connected(&self, _display: VrDisplay) {}
        fn on_vr_display_disconnected(&self, _display: VrDisplay) {}
        fn on_vr_display_present_change(&self, _display: VrDisplay, _presenting: bool) {}
    }

    struct AxisPresentationDelegate;
    impl PresentationDelegate for AxisPresentationDelegate {
        fn on_presentation_available(&self, _available: bool) {}
        fn on_presentation_connection(&self, _connection: PresentationConnection) {}
    }

    struct AxisPaymentDelegate;
    impl PaymentDelegate for AxisPaymentDelegate {
        fn show_payment_request(&self, _options: PaymentOptions) -> PaymentResult { PaymentResult::Error("Not implemented".into()) }
    }

    struct AxisCredentialDelegate;
    impl CredentialDelegate for AxisCredentialDelegate {
        fn request_credential(&self, _options: CredentialOptions) -> CredentialResult { CredentialResult::Error("Not implemented".into()) }
    }

    struct AxisWebShareDelegate;
    impl WebShareDelegate for AxisWebShareDelegate {
        fn share(&self, _data: WebShareData) -> WebShareResult { WebShareResult::Error("Not implemented".into()) }
    }

    struct AxisClipboardHistoryDelegate;
    impl ClipboardHistoryDelegate for AxisClipboardHistoryDelegate {
        fn on_clipboard_history_changed(&self) {}
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn test_embedder_creation() {
            let embedder = AxisEmbedder::new(Uuid::new_v4());
            assert_eq!(embedder.title(), "New Tab");
            assert!(!embedder.is_loading());
        }
    }
}

// Re-export when servo feature is enabled
#[cfg(feature = "servo")]
pub use servo_impl::*;

// Stub types when servo feature is disabled
#[cfg(not(feature = "servo"))]
pub mod stub {
    use std::collections::HashMap;
    use url::Url;
    use uuid::Uuid;

    /// Embedder configuration (stub)
    #[derive(Debug, Clone, Default)]
    pub struct EmbedderConfig {
        pub webview_id: Uuid,
        pub enable_inspector: bool,
        pub inspector_port: Option<u16>,
    }

    /// Axis embedder (stub)
    #[derive(Debug, Clone)]
    pub struct AxisEmbedder {
        pub config: EmbedderConfig,
    }

    impl AxisEmbedder {
        pub fn new(webview_id: Uuid) -> Self {
            Self {
                config: EmbedderConfig {
                    webview_id,
                    ..Default::default()
                },
            }
        }

        pub fn with_config(config: EmbedderConfig) -> Self {
            Self { config }
        }

        pub fn webview_id(&self) -> Uuid {
            self.config.webview_id
        }

        pub fn title(&self) -> String {
            "New Tab".into()
        }

        pub fn url(&self) -> Option<Url> {
            None
        }

        pub fn is_loading(&self) -> bool {
            false
        }

        pub fn can_go_back(&self) -> bool {
            false
        }

        pub fn can_go_forward(&self) -> bool {
            false
        }

        pub fn favicon(&self) -> Option<String> {
            None
        }
    }
}

#[cfg(not(feature = "servo"))]
pub use stub::*;

#[cfg(test)]
mod tests {
    #[cfg(feature = "servo")]
    use super::servo_impl::*;
    #[cfg(not(feature = "servo"))]
    use super::stub::*;

    #[test]
    fn test_embedder_creation() {
        let embedder = AxisEmbedder::new(Uuid::new_v4());
        assert_eq!(embedder.title(), "New Tab");
        assert!(!embedder.is_loading());
    }
}