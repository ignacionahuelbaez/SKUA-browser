//! Servo WebView wrapper
//!
//! Provides a safe, ergonomic interface for creating and managing
//! Servo WebView instances.

#[cfg(feature = "servo")]
mod servo_impl {
    use std::sync::Arc;
    use parking_lot::RwLock;
    use url::Url;
    use uuid::Uuid;
    use raw_window_handle::HasWindowHandle;
    use tracing::{debug, info, warn};
    use async_trait::async_trait;

    use crate::{ServoError, ServoResult, initialize_servo, AxisEmbedder};
    use axis_core::navigation::WebView as WebViewTrait;

    /// WebView configuration
    #[derive(Debug, Clone)]
    pub struct WebViewConfig {
        /// Initial URL to load
        pub initial_url: Option<Url>,

        /// Enable JavaScript
        pub enable_javascript: bool,

        /// Enable WebGL
        pub enable_webgl: bool,

        /// Enable WebAssembly
        pub enable_wasm: bool,

        /// User agent string
        pub user_agent: Option<String>,

        /// Default zoom level
        pub default_zoom: f32,

        /// Private/incognito mode
        pub private: bool,

        /// Custom preferences
        pub preferences: std::collections::HashMap<String, String>,
    }

    impl Default for WebViewConfig {
        fn default() -> Self {
            Self {
                initial_url: None,
                enable_javascript: true,
                enable_webgl: true,
                enable_wasm: true,
                user_agent: None,
                default_zoom: 1.0,
                private: false,
                preferences: std::collections::HashMap::new(),
            }
        }
    }

    /// Handle to a WebView (for use in UI thread)
    #[derive(Debug, Clone)]
    pub struct WebViewHandle {
        id: Uuid,
        inner: Arc<WebViewInner>,
    }

    struct WebViewInner {
        // The actual servo-webview instance would go here
        // For now, we use a placeholder
        #[allow(dead_code)]
        webview: Option<servo_webview::WebView>,
        config: RwLock<WebViewConfig>,
        callbacks: RwLock<WebViewCallbacks>,
    }

    /// Callbacks for WebView events
    struct WebViewCallbacks {
        on_title_change: Option<Box<dyn Fn(String) + Send + Sync>>,
        on_url_change: Option<Box<dyn Fn(Url) + Send + Sync>>,
        on_load_start: Option<Box<dyn Fn() + Send + Sync>>,
        on_load_end: Option<Box<dyn Fn(Result<(), String>) + Send + Sync>>,
        on_console_message: Option<Box<dyn Fn(ConsoleMessage) + Send + Sync>>,
        on_favicon_change: Option<Box<dyn Fn(String) + Send + Sync>>,
        on_permission_request: Option<Box<dyn Fn(PermissionRequest) -> PermissionResponse + Send + Sync>>,
    }

    /// Console message from page
    #[derive(Debug, Clone)]
    pub struct ConsoleMessage {
        pub level: ConsoleLevel,
        pub message: String,
        pub source: Option<String>,
        pub line: Option<u32>,
    }

    /// Console log level
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum ConsoleLevel {
        Debug,
        Info,
        Warning,
        Error,
    }

    /// Permission request from page
    #[derive(Debug, Clone)]
    pub struct PermissionRequest {
        pub permission_type: PermissionType,
        pub origin: Url,
    }

    /// Permission types
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum PermissionType {
        Geolocation,
        Camera,
        Microphone,
        Notifications,
        ClipboardRead,
        ClipboardWrite,
        Fullscreen,
        PointerLock,
    }

    /// Permission response
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum PermissionResponse {
        Allow,
        Deny,
        Dismiss,
    }

    /// Main WebView struct
    pub struct ServoWebView {
        handle: WebViewHandle,
        embedder: Arc<AxisEmbedder>,
    }

    impl ServoWebView {
        /// Create a new WebView with the given configuration
        pub fn new(config: WebViewConfig, window_handle: &dyn HasWindowHandle) -> ServoResult<Self> {
            initialize_servo()?;

            let id = Uuid::new_v4();
            info!("Creating Servo WebView: {}", id);

            // Create embedder for this WebView
            let embedder = Arc::new(AxisEmbedder::new(id));

            // Create the actual servo-webview instance
            // This requires a native window handle
            let raw_handle = window_handle.window_handle()
                .map_err(|e| ServoError::InvalidHandle(e.to_string()))?;

            // TODO: Actually create servo_webview::WebView
            // let webview = servo_webview::WebViewBuilder::new()
            //     .with_embedder(embedder.clone())
            //     .with_window_handle(raw_handle)
            //     .build()?;

            let inner = WebViewInner {
                webview: None, // Placeholder
                config: RwLock::new(config.clone()),
                callbacks: RwLock::new(WebViewCallbacks::default()),
            };

            let handle = WebViewHandle {
                id,
                inner: Arc::new(inner),
            };

            // Load initial URL if provided
            if let Some(url) = config.initial_url {
                // WebView would navigate here
                debug!("WebView {} initial URL: {}", id, url);
            }

            Ok(Self { handle, embedder })
        }

        /// Get WebView handle for sharing
        pub fn handle(&self) -> WebViewHandle {
            self.handle.clone()
        }

        /// Get WebView ID
        pub fn id(&self) -> Uuid {
            self.handle.id
        }

        /// Navigate to a URL
        pub async fn navigate(&self, url: &Url) -> ServoResult<()> {
            debug!("WebView {} navigating to: {}", self.handle.id, url);

            // Notify load start
            self.notify_load_start();

            // TODO: Actually navigate
            // self.handle.inner.webview.as_ref().unwrap().navigate(url.as_str())?;

            // Simulate async navigation
            tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;

            // Notify load end (success)
            self.notify_load_end(Ok(()));

            Ok(())
        }

        /// Go back in history
        pub async fn go_back(&self) -> ServoResult<()> {
            debug!("WebView {} going back", self.handle.id);
            // self.handle.inner.webview.as_ref().unwrap().go_back()?;
            Ok(())
        }

        /// Go forward in history
        pub async fn go_forward(&self) -> ServoResult<()> {
            debug!("WebView {} going forward", self.handle.id);
            // self.handle.inner.webview.as_ref().unwrap().go_forward()?;
            Ok(())
        }

        /// Reload current page
        pub async fn reload(&self) -> ServoResult<()> {
            debug!("WebView {} reloading", self.handle.id);
            // self.handle.inner.webview.as_ref().unwrap().reload()?;
            Ok(())
        }

        /// Stop loading
        pub async fn stop(&self) -> ServoResult<()> {
            debug!("WebView {} stopping", self.handle.id);
            // self.handle.inner.webview.as_ref().unwrap().stop()?;
            Ok(())
        }

        /// Check if can go back
        pub fn can_go_back(&self) -> bool {
            // self.handle.inner.webview.as_ref().unwrap().can_go_back()
            false // Placeholder
        }

        /// Check if can go forward
        pub fn can_go_forward(&self) -> bool {
            // self.handle.inner.webview.as_ref().unwrap().can_go_forward()
            false // Placeholder
        }

        /// Set zoom level
        pub fn set_zoom(&self, zoom: f32) {
            let zoom = zoom.clamp(0.25, 5.0);
            debug!("WebView {} zoom: {}", self.handle.id, zoom);
            // self.handle.inner.webview.as_ref().unwrap().set_zoom(zoom);
            self.handle.inner.config.write().default_zoom = zoom;
        }

        /// Get zoom level
        pub fn zoom(&self) -> f32 {
            self.handle.inner.config.read().default_zoom
        }

        /// Evaluate JavaScript
        pub async fn evaluate_js(&self, script: &str) -> ServoResult<serde_json::Value> {
            debug!("WebView {} evaluating JS: {}", self.handle.id, script);
            // let result = self.handle.inner.webview.as_ref().unwrap().evaluate_script(script)?;
            // Ok(result)
            Ok(serde_json::Value::Null)
        }

        /// Set title change callback
        pub fn on_title_change<F>(&self, callback: F)
        where
            F: Fn(String) + Send + Sync + 'static,
        {
            self.handle.inner.callbacks.write().on_title_change = Some(Box::new(callback));
        }

        /// Set URL change callback
        pub fn on_url_change<F>(&self, callback: F)
        where
            F: Fn(Url) + Send + Sync + 'static,
        {
            self.handle.inner.callbacks.write().on_url_change = Some(Box::new(callback));
        }

        /// Set load start callback
        pub fn on_load_start<F>(&self, callback: F)
        where
            F: Fn() + Send + Sync + 'static,
        {
            self.handle.inner.callbacks.write().on_load_start = Some(Box::new(callback));
        }

        /// Set load end callback
        pub fn on_load_end<F>(&self, callback: F)
        where
            F: Fn(Result<(), String>) + Send + Sync + 'static,
        {
            self.handle.inner.callbacks.write().on_load_end = Some(Box::new(callback));
        }

        /// Set console message callback
        pub fn on_console_message<F>(&self, callback: F)
        where
            F: Fn(ConsoleMessage) + Send + Sync + 'static,
        {
            self.handle.inner.callbacks.write().on_console_message = Some(Box::new(callback));
        }

        /// Set favicon change callback
        pub fn on_favicon_change<F>(&self, callback: F)
        where
            F: Fn(String) + Send + Sync + 'static,
        {
            self.handle.inner.callbacks.write().on_favicon_change = Some(Box::new(callback));
        }

        /// Set permission request callback
        pub fn on_permission_request<F>(&self, callback: F)
        where
            F: Fn(PermissionRequest) -> PermissionResponse + Send + Sync + 'static,
        {
            self.handle.inner.callbacks.write().on_permission_request = Some(Box::new(callback));
        }

        // Internal notification methods
        fn notify_load_start(&self) {
            if let Some(cb) = &self.handle.inner.callbacks.read().on_load_start {
                cb();
            }
        }

        fn notify_load_end(&self, result: Result<(), String>) {
            if let Some(cb) = &self.handle.inner.callbacks.read().on_load_end {
                cb(result);
            }
        }

        /// Get the embedder for this WebView
        pub fn embedder(&self) -> Arc<AxisEmbedder> {
            self.embedder.clone()
        }
    }

    impl Default for WebViewCallbacks {
        fn default() -> Self {
            Self {
                on_title_change: None,
                on_url_change: None,
                on_load_start: None,
                on_load_end: None,
                on_console_message: None,
                on_favicon_change: None,
                on_permission_request: None,
            }
        }
    }

    /// WebView factory for creating WebViews per tab
    pub struct WebViewFactory {
        // Configuration template
        default_config: WebViewConfig,
    }

    impl WebViewFactory {
        pub fn new(default_config: WebViewConfig) -> Self {
            Self { default_config }
        }

        /// Create a WebView for a tab
        pub fn create_webview(&self, window_handle: &dyn HasWindowHandle, private: bool) -> ServoResult<ServoWebView> {
            let mut config = self.default_config.clone();
            config.private = private;
            ServoWebView::new(config, window_handle)
        }
    }

    #[async_trait]
    impl WebViewTrait for ServoWebView {
        async fn navigate(&self, url: &Url) -> Result<(), axis_core::navigation::NavigationError> {
            self.navigate(url).await.map_err(|e| axis_core::navigation::NavigationError::WebView(e.to_string()))
        }

        async fn go_back(&self) -> Result<(), axis_core::navigation::NavigationError> {
            self.go_back().await.map_err(|e| axis_core::navigation::NavigationError::WebView(e.to_string()))
        }

        async fn go_forward(&self) -> Result<(), axis_core::navigation::NavigationError> {
            self.go_forward().await.map_err(|e| axis_core::navigation::NavigationError::WebView(e.to_string()))
        }

        async fn reload(&self) -> Result<(), axis_core::navigation::NavigationError> {
            self.reload().await.map_err(|e| axis_core::navigation::NavigationError::WebView(e.to_string()))
        }

        async fn stop(&self) -> Result<(), axis_core::navigation::NavigationError> {
            self.stop().await.map_err(|e| axis_core::navigation::NavigationError::WebView(e.to_string()))
        }

        fn can_go_back(&self) -> bool {
            self.can_go_back()
        }

        fn can_go_forward(&self) -> bool {
            self.can_go_forward()
        }

        fn set_zoom(&self, zoom: f32) {
            self.set_zoom(zoom)
        }

        fn zoom(&self) -> f32 {
            self.zoom()
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn test_webview_config_default() {
            let config = WebViewConfig::default();
            assert!(config.enable_javascript);
            assert!(config.enable_webgl);
            assert_eq!(config.default_zoom, 1.0);
        }

        #[test]
        fn test_webview_handle_clone() {
            // This would require a real WebView to test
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

    /// WebView configuration (stub)
    #[derive(Debug, Clone, Default)]
    pub struct WebViewConfig {
        pub initial_url: Option<Url>,
        pub enable_javascript: bool,
        pub enable_webgl: bool,
        pub enable_wasm: bool,
        pub user_agent: Option<String>,
        pub default_zoom: f32,
        pub private: bool,
        pub preferences: HashMap<String, String>,
    }

    impl Default for WebViewConfig {
        fn default() -> Self {
            Self {
                initial_url: None,
                enable_javascript: true,
                enable_webgl: true,
                enable_wasm: true,
                user_agent: None,
                default_zoom: 1.0,
                private: false,
                preferences: HashMap::new(),
            }
        }
    }

    /// WebView handle (stub)
    #[derive(Debug, Clone)]
    pub struct WebViewHandle {
        pub id: Uuid,
    }

    /// Console message (stub)
    #[derive(Debug, Clone)]
    pub struct ConsoleMessage {
        pub level: ConsoleLevel,
        pub message: String,
        pub source: Option<String>,
        pub line: Option<u32>,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum ConsoleLevel {
        Debug,
        Info,
        Warning,
        Error,
    }

    /// Permission request (stub)
    #[derive(Debug, Clone)]
    pub struct PermissionRequest {
        pub permission_type: PermissionType,
        pub origin: Url,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum PermissionType {
        Geolocation,
        Camera,
        Microphone,
        Notifications,
        ClipboardRead,
        ClipboardWrite,
        Fullscreen,
        PointerLock,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum PermissionResponse {
        Allow,
        Deny,
        Dismiss,
    }

    /// WebView factory (stub)
    #[derive(Debug, Clone)]
    pub struct WebViewFactory {
        pub default_config: WebViewConfig,
    }

    impl WebViewFactory {
        pub fn new(default_config: WebViewConfig) -> Self {
            Self { default_config }
        }

        pub fn create_webview(&self, _window_handle: &dyn raw_window_handle::HasWindowHandle, _private: bool) -> crate::ServoResult<()> {
            Err(crate::ServoError::ConfigurationError("Servo feature not enabled".into()))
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
    fn test_webview_config_default() {
        let config = WebViewConfig::default();
        assert!(config.enable_javascript);
        assert!(config.enable_webgl);
        assert_eq!(config.default_zoom, 1.0);
    }
}