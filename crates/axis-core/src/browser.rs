//! Browser instance - main entry point for the browser core
//!
//! Manages tabs, windows, configuration, and coordinates all subsystems.

use std::collections::HashMap;
use std::sync::Arc;
use parking_lot::RwLock;
use uuid::Uuid;
use tracing::{info, debug, warn, trace};

use crate::config::{BrowserConfig, ConfigManager, ConfigError};
use crate::navigation::{NavigationController, NavigationAction, NavigationError, WebViewFactory, TabRegistry};
use crate::tab::{Tab, TabId, TabState, SerializedTab};
use crate::AxisError;

/// Browser builder for fluent construction
pub struct BrowserBuilder {
    config: Option<BrowserConfig>,
    config_manager: Option<ConfigManager>,
}

impl BrowserBuilder {
    pub fn new() -> Self {
        Self {
            config: None,
            config_manager: None,
        }
    }

    pub fn config(mut self, config: BrowserConfig) -> Self {
        self.config = Some(config);
        self
    }

    pub fn config_manager(mut self, manager: ConfigManager) -> Self {
        self.config_manager = Some(manager);
        self
    }

    pub fn build(self) -> Result<Browser, AxisError> {
        let config_manager = self.config_manager.unwrap_or_else(|| ConfigManager::new().unwrap());
        let config = self.config.unwrap_or_else(|| config_manager.get().clone());

        let browser = Browser::new(config_manager, config);
        Ok(browser)
    }
}

impl Default for BrowserBuilder {
    fn default() -> Self {
        Self::new()
    }
}

/// Main browser instance
pub struct Browser {
    config_manager: ConfigManager,
    config: RwLock<BrowserConfig>,
    tabs: RwLock<HashMap<TabId, Arc<Tab>>>,
    active_tab: RwLock<Option<TabId>>,
    navigation_controller: RwLock<Option<Arc<NavigationController>>>,
    window_count: RwLock<usize>,
    /// Callbacks for browser events
    on_tab_created: RwLock<Vec<Arc<dyn Fn(TabId) + Send + Sync>>>,
    on_tab_closed: RwLock<Vec<Arc<dyn Fn(TabId) + Send + Sync>>>,
    on_active_tab_changed: RwLock<Vec<Arc<dyn Fn(Option<TabId>) + Send + Sync>>>,
}

impl Browser {
    /// Create a new browser instance
    fn new(config_manager: ConfigManager, config: BrowserConfig) -> Self {
        info!("Initializing AXIS Browser core");
        Self {
            config_manager,
            config: RwLock::new(config),
            tabs: RwLock::new(HashMap::new()),
            active_tab: RwLock::new(None),
            navigation_controller: RwLock::new(None),
            window_count: RwLock::new(0),
            on_tab_created: RwLock::new(Vec::new()),
            on_tab_closed: RwLock::new(Vec::new()),
            on_active_tab_changed: RwLock::new(Vec::new()),
        }
    }

    /// Get a builder for constructing a browser
    pub fn builder() -> BrowserBuilder {
        BrowserBuilder::new()
    }

    /// Initialize with navigation controller and webview factory
    pub fn initialize(
        &self,
        webview_factory: Arc<dyn WebViewFactory>,
    ) -> Result<(), AxisError> {
        let config = self.config.read();
        let tabs_registry: Arc<dyn TabRegistry> = Arc::new(BrowserTabRegistry {
            browser_ptr: self as *const Browser as usize,
        });

        // TODO: Use proper Arc<Browser> self-reference pattern
        // For now, create a simple controller
        let controller = NavigationController::new(
            tabs_registry,
            webview_factory,
            config.general.homepage.clone(),
        );

        *self.navigation_controller.write() = Some(Arc::new(controller));
        info!("Browser initialized with navigation controller");
        Ok(())
    }

    /// Get current configuration
    pub fn config(&self) -> parking_lot::RwLockReadGuard<'_, BrowserConfig> {
        self.config.read()
    }

    /// Get mutable configuration
    pub fn config_mut(&self) -> parking_lot::RwLockWriteGuard<'_, BrowserConfig> {
        self.config.write()
    }

    /// Get config manager for persistence
    pub fn config_manager(&self) -> &ConfigManager {
        &self.config_manager
    }

    /// Create a new tab
    pub fn new_tab(&self, url: Option<url::Url>, private: bool) -> TabId {
        let tab = Arc::new(Tab::new(url, private));
        let tab_id = tab.id();

        // Note: State change callback should be set up by the caller if needed
        // to avoid self-referential issues

        self.tabs.write().insert(tab_id, tab.clone());
        debug!("Created tab: {}", tab_id);

        // Notify listeners
        for callback in self.on_tab_created.read().iter() {
            callback(tab_id);
        }

        // If no active tab, make this one active
        if self.active_tab.read().is_none() {
            self.set_active_tab(Some(tab_id));
        }

        tab_id
    }

    /// Create a new tab and make it active
    pub fn new_tab_active(&self, url: Option<url::Url>, private: bool) -> TabId {
        let tab_id = self.new_tab(url, private);
        self.set_active_tab(Some(tab_id));
        tab_id
    }

    /// Get a tab by ID
    pub fn get_tab(&self, tab_id: TabId) -> Option<Arc<Tab>> {
        self.tabs.read().get(&tab_id).cloned()
    }

    /// Get all tabs
    pub fn all_tabs(&self) -> Vec<Arc<Tab>> {
        self.tabs.read().values().cloned().collect()
    }

    /// Get active tab ID
    pub fn active_tab_id(&self) -> Option<TabId> {
        *self.active_tab.read()
    }

    /// Get active tab
    pub fn active_tab(&self) -> Option<Arc<Tab>> {
        self.active_tab_id().and_then(|id| self.get_tab(id))
    }

    /// Set active tab
    pub fn set_active_tab(&self, tab_id: Option<TabId>) {
        let mut active = self.active_tab.write();
        *active = tab_id;
        drop(active);

        // Notify listeners
        for callback in self.on_active_tab_changed.read().iter() {
            callback(tab_id);
        }
        debug!("Active tab changed to: {:?}", tab_id);
    }

    /// Close a tab
    pub fn close_tab(&self, tab_id: TabId) -> bool {
        let removed = self.tabs.write().remove(&tab_id).is_some();
        if removed {
            debug!("Closed tab: {}", tab_id);

            // Notify listeners
            for callback in self.on_tab_closed.read().iter() {
                callback(tab_id);
            }

            // If this was the active tab, select another
            if self.active_tab_id() == Some(tab_id) {
                let tabs = self.tabs.read();
                let new_active = tabs.keys().next().copied();
                drop(tabs);
                self.set_active_tab(new_active);
            }
        }
        removed
    }

    /// Navigate active tab
    pub async fn navigate(&self, action: NavigationAction) -> Result<(), NavigationError> {
        if let Some(tab_id) = self.active_tab_id() {
            if let Some(controller) = self.navigation_controller.read().as_ref() {
                controller.handle_action(tab_id, action).await
            } else {
                Err(NavigationError::Failed("Navigation controller not initialized".into()))
            }
        } else {
            Err(NavigationError::Failed("No active tab".into()))
        }
    }

    /// Navigate specific tab
    pub async fn navigate_tab(&self, tab_id: TabId, action: NavigationAction) -> Result<(), NavigationError> {
        if let Some(controller) = self.navigation_controller.read().as_ref() {
            controller.handle_action(tab_id, action).await
        } else {
            Err(NavigationError::Failed("Navigation controller not initialized".into()))
        }
    }

    /// Register callback for tab creation
    pub fn on_tab_created<F>(&self, callback: F)
    where
        F: Fn(TabId) + Send + Sync + 'static,
    {
        self.on_tab_created.write().push(Arc::new(callback));
    }

    /// Register callback for tab closure
    pub fn on_tab_closed<F>(&self, callback: F)
    where
        F: Fn(TabId) + Send + Sync + 'static,
    {
        self.on_tab_closed.write().push(Arc::new(callback));
    }

    /// Register callback for active tab change
    pub fn on_active_tab_changed<F>(&self, callback: F)
    where
        F: Fn(Option<TabId>) + Send + Sync + 'static,
    {
        self.on_active_tab_changed.write().push(Arc::new(callback));
    }

    /// Notify tab state change (called from Tab callback)
    fn notify_tab_state_change(&self, tab_id: TabId, state: &TabState) {
        // This can be used by UI to update tab bar, address bar, etc.
        // The actual notification happens via the Tab's on_state_change callback
        trace!("Tab {} state changed: title='{}', loading={}", tab_id, state.title, state.loading);
    }

    /// Increment window count
    pub fn add_window(&self) {
        *self.window_count.write() += 1;
    }

    /// Decrement window count
    pub fn remove_window(&self) -> bool {
        let mut count = self.window_count.write();
        if *count > 0 {
            *count -= 1;
            *count == 0
        } else {
            false
        }
    }

    /// Get window count
    pub fn window_count(&self) -> usize {
        *self.window_count.read()
    }

    /// Check if browser should quit (no windows)
    pub fn should_quit(&self) -> bool {
        self.window_count() == 0
    }

    /// Save session for restore
    pub fn save_session(&self) -> Vec<SerializedTab> {
        self.tabs.read().values().map(|t| t.serialize()).collect()
    }

    /// Restore session
    pub fn restore_session(&self, tabs: Vec<SerializedTab>) {
        for serialized in tabs {
            let tab = Arc::new(Tab::deserialize(serialized));
            let tab_id = tab.id();
            self.tabs.write().insert(tab_id, tab);
        }

        // Set first tab as active if any
        if self.active_tab.read().is_none() {
            let first = self.tabs.read().keys().next().copied();
            self.set_active_tab(first);
        }
    }

    /// Shutdown browser
    pub fn shutdown(&self) {
        info!("Shutting down browser");
        // Save config
        if let Err(e) = self.config_manager.save() {
            warn!("Failed to save config on shutdown: {}", e);
        }
        // Close all tabs
        self.tabs.write().clear();
        *self.active_tab.write() = None;
    }
}

/// Tab registry implementation for Browser
struct BrowserTabRegistry {
    // We can't hold a direct reference to Browser due to ownership
    // In practice, this would use Arc<Browser> and weak references
    browser_ptr: usize,
}

impl TabRegistry for BrowserTabRegistry {
    fn get(&self, tab_id: TabId) -> Option<Arc<Tab>> {
        // This is a placeholder - real implementation would use proper Arc<Browser>
        // For now, return None (navigation will fail)
        None
    }

    fn all(&self) -> Vec<Arc<Tab>> {
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use url::Url;

    #[test]
    fn test_browser_creation() {
        let browser = Browser::builder().build().unwrap();
        assert_eq!(browser.window_count(), 0);
        assert!(browser.active_tab_id().is_none());
    }

    #[test]
    fn test_tab_management() {
        let browser = Browser::builder().build().unwrap();

        let tab1 = browser.new_tab(None, false);
        assert_eq!(browser.all_tabs().len(), 1);
        assert_eq!(browser.active_tab_id(), Some(tab1));

        let tab2 = browser.new_tab(None, false);
        assert_eq!(browser.all_tabs().len(), 2);
        // tab1 should still be active
        assert_eq!(browser.active_tab_id(), Some(tab1));

        let tab3 = browser.new_tab_active(None, false);
        assert_eq!(browser.active_tab_id(), Some(tab3));

        browser.close_tab(tab1);
        assert_eq!(browser.all_tabs().len(), 2);
        // tab3 should still be active
        assert_eq!(browser.active_tab_id(), Some(tab3));

        browser.close_tab(tab3);
        // tab2 should become active
        assert_eq!(browser.active_tab_id(), Some(tab2));
    }

    #[test]
    fn test_private_tab() {
        let browser = Browser::builder().build().unwrap();
        let tab_id = browser.new_tab(None, true);
        let tab = browser.get_tab(tab_id).unwrap();
        assert!(tab.state().private);
    }

    #[test]
    fn test_session_save_restore() {
        let browser = Browser::builder().build().unwrap();

        let tab1 = browser.new_tab(Some(Url::parse("https://example.com").unwrap()), false);
        browser.get_tab(tab1).unwrap().set_title("Example".into());

        let tab2 = browser.new_tab(Some(Url::parse("https://example.org").unwrap()), true);
        browser.get_tab(tab2).unwrap().set_title("Example Org".into());

        browser.set_active_tab(Some(tab2));

        let session = browser.save_session();
        assert_eq!(session.len(), 2);

        // Create new browser and restore
        let browser2 = Browser::builder().build().unwrap();
        browser2.restore_session(session);

        assert_eq!(browser2.all_tabs().len(), 2);
        assert!(browser2.get_tab(tab1).unwrap().state().title == "Example");
        assert!(browser2.get_tab(tab2).unwrap().state().private);
    }
}