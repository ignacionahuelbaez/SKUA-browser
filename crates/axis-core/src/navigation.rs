//! Navigation controller for SKUA Browser
//!
//! Handles URL parsing, navigation actions, and coordinates between
// UI and the underlying webview.

use std::sync::Arc;
use url::Url;
use thiserror::Error;
use tracing::{debug, warn};
use async_trait::async_trait;

use crate::tab::{Tab, TabId};

/// Navigation errors
#[derive(Debug, Error)]
pub enum NavigationError {
    #[error("Invalid URL: {0}")]
    InvalidUrl(String),

    #[error("URL parse error: {0}")]
    UrlParse(#[from] url::ParseError),

    #[error("Tab not found: {0}")]
    TabNotFound(TabId),

    #[error("Navigation cancelled")]
    Cancelled,

    #[error("Navigation failed: {0}")]
    Failed(String),

    #[error("WebView error: {0}")]
    WebView(String),
}

/// Navigation actions from UI
#[derive(Debug, Clone)]
pub enum NavigationAction {
    /// Navigate to a URL (from address bar)
    LoadUrl(String),

    /// Go back in history
    GoBack,

    /// Go forward in history
    GoForward,

    /// Reload current page
    Reload,

    /// Stop loading
    Stop,

    /// Navigate to homepage
    GoHome,
}

/// Trait for webview implementations
#[async_trait]
pub trait WebView: Send + Sync {
    /// Navigate to a URL
    async fn navigate(&self, url: &Url) -> Result<(), NavigationError>;

    /// Go back in history
    async fn go_back(&self) -> Result<(), NavigationError>;

    /// Go forward in history
    async fn go_forward(&self) -> Result<(), NavigationError>;

    /// Reload current page
    async fn reload(&self) -> Result<(), NavigationError>;

    /// Stop loading
    async fn stop(&self) -> Result<(), NavigationError>;

    /// Check if can go back
    fn can_go_back(&self) -> bool;

    /// Check if can go forward
    fn can_go_forward(&self) -> bool;

    /// Set zoom level
    fn set_zoom(&self, zoom: f32);

    /// Get zoom level
    fn zoom(&self) -> f32;
}

/// Navigation controller - coordinates UI actions with tabs and webview
pub struct NavigationController {
    tabs: Arc<dyn TabRegistry>,
    webview_factory: Arc<dyn WebViewFactory>,
    homepage: String,
}

impl NavigationController {
    pub fn new(
        tabs: Arc<dyn TabRegistry>,
        webview_factory: Arc<dyn WebViewFactory>,
        homepage: String,
    ) -> Self {
        Self {
            tabs,
            webview_factory,
            homepage,
        }
    }

    /// Handle a navigation action for a specific tab
    pub async fn handle_action(
        &self,
        tab_id: TabId,
        action: NavigationAction,
    ) -> Result<(), NavigationError> {
        match action {
            NavigationAction::LoadUrl(input) => self.navigate_to(tab_id, &input).await,
            NavigationAction::GoBack => self.go_back(tab_id).await,
            NavigationAction::GoForward => self.go_forward(tab_id).await,
            NavigationAction::Reload => self.reload(tab_id).await,
            NavigationAction::Stop => self.stop(tab_id).await,
            NavigationAction::GoHome => self.go_home(tab_id).await,
        }
    }

    /// Navigate to a URL (handles search queries, fixes up URLs)
    async fn navigate_to(&self, tab_id: TabId, input: &str) -> Result<(), NavigationError> {
        let url = self.resolve_url(input)?;
        debug!("Resolved '{}' to '{}'", input, url);

        let tab = self.tabs.get(tab_id).ok_or(NavigationError::TabNotFound(tab_id))?;
        let webview = self.webview_factory.get_webview(tab_id);

        // Update tab state
        tab.navigate(url.clone());

        // Navigate in webview
        webview.navigate(&url).await?;

        Ok(())
    }

    /// Resolve user input to a valid URL
    fn resolve_url(&self, input: &str) -> Result<Url, NavigationError> {
        let input = input.trim();

        // Try parsing as URL first
        if let Ok(url) = Url::parse(input) {
            // Ensure it has a scheme
            if url.scheme() == "file" || url.scheme().starts_with("http") {
                return Ok(url);
            }
        }

        // Check if it looks like a domain/IP with optional path
        let looks_like_domain = input.contains('.')
            && !input.contains(' ')
            && (input.contains('.') || input.starts_with("localhost"));

        if looks_like_domain {
            // Try with https://
            if let Ok(url) = Url::parse(&format!("https://{}", input)) {
                return Ok(url);
            }
        }

        // Treat as search query
        let search_url = format!(
            "https://duckduckgo.com/?q={}",
            urlencoding::encode(input)
        );
        Url::parse(&search_url).map_err(|e| NavigationError::UrlParse(e))
    }

    async fn go_back(&self, tab_id: TabId) -> Result<(), NavigationError> {
        let tab = self.tabs.get(tab_id).ok_or(NavigationError::TabNotFound(tab_id))?;
        let webview = self.webview_factory.get_webview(tab_id);

        if let Some(url) = tab.go_back() {
            webview.navigate(&url).await?;
        } else {
            warn!("Tab {} cannot go back", tab_id);
        }
        Ok(())
    }

    async fn go_forward(&self, tab_id: TabId) -> Result<(), NavigationError> {
        let tab = self.tabs.get(tab_id).ok_or(NavigationError::TabNotFound(tab_id))?;
        let webview = self.webview_factory.get_webview(tab_id);

        if let Some(url) = tab.go_forward() {
            webview.navigate(&url).await?;
        } else {
            warn!("Tab {} cannot go forward", tab_id);
        }
        Ok(())
    }

    async fn reload(&self, tab_id: TabId) -> Result<(), NavigationError> {
        let webview = self.webview_factory.get_webview(tab_id);
        webview.reload().await
    }

    async fn stop(&self, tab_id: TabId) -> Result<(), NavigationError> {
        let webview = self.webview_factory.get_webview(tab_id);
        webview.stop().await
    }

    async fn go_home(&self, tab_id: TabId) -> Result<(), NavigationError> {
        self.navigate_to(tab_id, &self.homepage).await
    }
}

/// Registry for accessing tabs by ID
#[async_trait]
pub trait TabRegistry: Send + Sync {
    fn get(&self, tab_id: TabId) -> Option<Arc<Tab>>;
    fn all(&self) -> Vec<Arc<Tab>>;
}

/// Factory for creating/getting webviews per tab
#[async_trait]
pub trait WebViewFactory: Send + Sync {
    fn get_webview(&self, tab_id: TabId) -> Arc<dyn WebView>;
}

/// URL encoding utility (inline to avoid extra dep for simple case)
mod urlencoding {
    pub fn encode(input: &str) -> String {
        let mut result = String::with_capacity(input.len() * 3);
        for byte in input.bytes() {
            match byte {
                b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                    result.push(byte as char);
                }
                b' ' => result.push('+'),
                _ => {
                    result.push('%');
                    result.push_str(&format!("{:02X}", byte));
                }
            }
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_resolve_url_exact() {
        let controller = create_test_controller();
        assert_eq!(
            controller.resolve_url("https://example.com").unwrap().as_str(),
            "https://example.com/"
        );
        assert_eq!(
            controller.resolve_url("http://localhost:3000/path").unwrap().as_str(),
            "http://localhost:3000/path"
        );
    }

    #[test]
    fn test_resolve_url_domain() {
        let controller = create_test_controller();
        let url = controller.resolve_url("example.com").unwrap();
        assert_eq!(url.scheme(), "https");
        assert_eq!(url.host_str(), Some("example.com"));
    }

    #[test]
    fn test_resolve_url_search() {
        let controller = create_test_controller();
        let url = controller.resolve_url("rust programming").unwrap();
        assert_eq!(url.scheme(), "https");
        assert_eq!(url.host_str(), Some("duckduckgo.com"));
        assert!(url.query().unwrap().contains("rust+programming"));
    }

    #[test]
    fn test_resolve_url_localhost() {
        let controller = create_test_controller();
        let url = controller.resolve_url("localhost:8080").unwrap();
        assert_eq!(url.scheme(), "https");
        assert_eq!(url.host_str(), Some("localhost:8080"));
    }

    fn create_test_controller() -> NavigationController {
        // This is a placeholder - real tests would use mock implementations
        unimplemented!("Test controller creation requires mocks")
    }
}