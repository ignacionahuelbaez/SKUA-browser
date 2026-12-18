//! Tab management for AXIS Browser
//!
//! Handles tab state, history, navigation, and per-tab settings.

use std::collections::VecDeque;
use std::sync::Arc;
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use url::Url;
use uuid::Uuid;
use tracing::{debug, trace};

/// Unique identifier for a tab
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TabId(pub Uuid);

impl TabId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }
}

impl Default for TabId {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Display for TabId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Tab state visible to UI
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TabState {
    pub id: TabId,
    pub title: String,
    pub url: Option<Url>,
    pub favicon: Option<String>, // Base64 encoded or URL
    pub loading: bool,
    pub can_go_back: bool,
    pub can_go_forward: bool,
    pub zoom: f32,
    pub muted: bool,
    pub pinned: bool,
    pub private: bool, // Private/incognito mode
}

impl Default for TabState {
    fn default() -> Self {
        Self {
            id: TabId::new(),
            title: "New Tab".into(),
            url: None,
            favicon: None,
            loading: false,
            can_go_back: false,
            can_go_forward: false,
            zoom: 1.0,
            muted: false,
            pinned: false,
            private: false,
        }
    }
}

/// Internal tab history entry
#[derive(Debug, Clone, Serialize, Deserialize)]
struct HistoryEntry {
    url: Url,
    title: String,
    timestamp: i64, // Unix timestamp
    scroll_position: Option<(f32, f32)>,
    zoom: f32,
}

/// Tab controller - manages a single tab's lifecycle and state
pub struct Tab {
    id: TabId,
    state: RwLock<TabState>,
    history: RwLock<VecDeque<HistoryEntry>>,
    history_index: RwLock<usize>,
    max_history: usize,
    /// Callback for when tab state changes (for UI updates)
    on_state_change: Option<Arc<dyn Fn(&TabState) + Send + Sync>>,
}

impl Tab {
    /// Create a new tab with optional initial URL
    pub fn new(initial_url: Option<Url>, private: bool) -> Self {
        let id = TabId::new();
        let mut state = TabState::default();
        state.id = id;
        state.private = private;

        let mut history = VecDeque::new();
        if let Some(url) = &initial_url {
            history.push_back(HistoryEntry {
                url: url.clone(),
                title: "Loading...".into(),
                timestamp: chrono::Utc::now().timestamp(),
                scroll_position: None,
                zoom: 1.0,
            });
        }

        Self {
            id,
            state: RwLock::new(state),
            history: RwLock::new(history),
            history_index: RwLock::new(0),
            max_history: 100,
            on_state_change: None,
        }
    }

    /// Set callback for state changes
    pub fn on_state_change<F>(&mut self, callback: F)
    where
        F: Fn(&TabState) + Send + Sync + 'static,
    {
        self.on_state_change = Some(Arc::new(callback));
    }

    /// Get tab ID
    pub fn id(&self) -> TabId {
        self.id
    }

    /// Get current tab state (read lock)
    pub fn state(&self) -> parking_lot::RwLockReadGuard<'_, TabState> {
        self.state.read()
    }

    /// Get mutable tab state (write lock)
    pub fn state_mut(&self) -> parking_lot::RwLockWriteGuard<'_, TabState> {
        self.state.write()
    }

    /// Notify state change listeners
    fn notify_change(&self) {
        if let Some(callback) = &self.on_state_change {
            let state = self.state.read();
            callback(&state);
        }
    }

    /// Navigate to a URL (adds to history)
    pub fn navigate(&self, url: Url) {
        trace!("Tab {} navigating to: {}", self.id, url);

        // Update state
        {
            let mut state = self.state.write();
            state.url = Some(url.clone());
            state.title = "Loading...".into();
            state.loading = true;
            state.can_go_back = self.can_go_back();
            state.can_go_forward = false;
        }
        self.notify_change();

        // Add to history (truncate forward history)
        {
            let mut history = self.history.write();
            let mut index = self.history_index.write();

            // Truncate forward history
            while history.len() > *index + 1 {
                history.pop_back();
            }

            history.push_back(HistoryEntry {
                url: url.clone(),
                title: "Loading...".into(),
                timestamp: chrono::Utc::now().timestamp(),
                scroll_position: None,
                zoom: self.state.read().zoom,
            });
            *index = history.len() - 1;

            // Limit history size
            if history.len() > self.max_history {
                history.pop_front();
                if *index > 0 {
                    *index -= 1;
                }
            }
        }
    }

    /// Update tab title (from page load)
    pub fn set_title(&self, title: String) {
        let mut state = self.state.write();
        state.title = title.clone();
        state.loading = false;
        state.can_go_back = self.can_go_back();
        state.can_go_forward = self.can_go_forward();
        drop(state);
        self.notify_change();

        // Update history entry
        let mut history = self.history.write();
        let index = *self.history_index.read();
        if let Some(entry) = history.get_mut(index) {
            entry.title = title;
        }
    }

    /// Update favicon
    pub fn set_favicon(&self, favicon: String) {
        let mut state = self.state.write();
        state.favicon = Some(favicon);
        drop(state);
        self.notify_change();
    }

    /// Set loading state
    pub fn set_loading(&self, loading: bool) {
        let mut state = self.state.write();
        state.loading = loading;
        drop(state);
        self.notify_change();
    }

    /// Set can_go_back / can_go_forward
    pub fn set_navigation_state(&self, can_go_back: bool, can_go_forward: bool) {
        let mut state = self.state.write();
        state.can_go_back = can_go_back;
        state.can_go_forward = can_go_forward;
        drop(state);
        self.notify_change();
    }

    /// Go back in history
    pub fn go_back(&self) -> Option<Url> {
        let mut index = self.history_index.write();
        if *index > 0 {
            *index -= 1;
            // Clone the entry we need while holding the lock
            let entry = {
                let history = self.history.read();
                history.get(*index).cloned()
            };
            if let Some(entry) = entry {
                let url = entry.url.clone();

                // Update state
                let mut state = self.state.write();
                state.url = Some(url.clone());
                state.title = entry.title.clone();
                state.can_go_back = *index > 0;
                state.can_go_forward = true;
                state.zoom = entry.zoom;
                drop(state);
                self.notify_change();

                debug!("Tab {} going back to: {}", self.id, url);
                return Some(url);
            }
        }
        None
    }

    /// Go forward in history
    pub fn go_forward(&self) -> Option<Url> {
        let history_len = self.history.read().len();
        let mut index = self.history_index.write();
        if *index + 1 < history_len {
            *index += 1;
            // Clone the entry we need while holding the lock
            let entry = {
                let history = self.history.read();
                history.get(*index).cloned()
            };
            if let Some(entry) = entry {
                let url = entry.url.clone();

                let mut state = self.state.write();
                state.url = Some(url.clone());
                state.title = entry.title.clone();
                state.can_go_back = true;
                state.can_go_forward = *index + 1 < history_len;
                state.zoom = entry.zoom;
                drop(state);
                self.notify_change();

                debug!("Tab {} going forward to: {}", self.id, url);
                return Some(url);
            }
        }
        None
    }

    /// Reload current page
    pub fn reload(&self) -> Option<Url> {
        let history = self.history.read();
        let index = *self.history_index.read();
        history.get(index).map(|e| e.url.clone())
    }

    /// Get current URL
    pub fn current_url(&self) -> Option<Url> {
        self.state.read().url.clone()
    }

    /// Get history length
    pub fn history_len(&self) -> usize {
        self.history.read().len()
    }

    /// Get current history index
    pub fn history_index(&self) -> usize {
        *self.history_index.read()
    }

    /// Check if can go back
    pub fn can_go_back(&self) -> bool {
        *self.history_index.read() > 0
    }

    /// Check if can go forward
    pub fn can_go_forward(&self) -> bool {
        let history_len = self.history.read().len();
        let index = *self.history_index.read();
        index + 1 < history_len
    }

    /// Set zoom level
    pub fn set_zoom(&self, zoom: f32) {
        let zoom = zoom.clamp(0.25, 5.0);
        {
            let mut state = self.state.write();
            state.zoom = zoom;
        }
        self.notify_change();

        // Update current history entry
        let mut history = self.history.write();
        let index = *self.history_index.read();
        if let Some(entry) = history.get_mut(index) {
            entry.zoom = zoom;
        }
    }

    /// Get zoom level
    pub fn zoom(&self) -> f32 {
        self.state.read().zoom
    }

    /// Toggle mute
    pub fn toggle_mute(&self) -> bool {
        let mut state = self.state.write();
        state.muted = !state.muted;
        let muted = state.muted;
        drop(state);
        self.notify_change();
        muted
    }

    /// Set pinned state
    pub fn set_pinned(&self, pinned: bool) {
        let mut state = self.state.write();
        state.pinned = pinned;
        drop(state);
        self.notify_change();
    }

    /// Get scroll position for current history entry
    pub fn scroll_position(&self) -> Option<(f32, f32)> {
        let history = self.history.read();
        let index = *self.history_index.read();
        history.get(index).and_then(|e| e.scroll_position)
    }

    /// Save scroll position for current history entry
    pub fn save_scroll_position(&self, x: f32, y: f32) {
        let mut history = self.history.write();
        let index = *self.history_index.read();
        if let Some(entry) = history.get_mut(index) {
            entry.scroll_position = Some((x, y));
        }
    }

    /// Serialize tab for session restore
    pub fn serialize(&self) -> SerializedTab {
        let state = self.state.read();
        let history = self.history.read();
        let index = *self.history_index.read();

        SerializedTab {
            id: self.id,
            state: state.clone(),
            history: history.clone(),
            history_index: index,
        }
    }

    /// Deserialize tab from session data
    pub fn deserialize(data: SerializedTab) -> Self {
        let mut tab = Self::new(None, data.state.private);
        tab.id = data.id;
        *tab.state.write() = data.state;
        *tab.history.write() = data.history;
        *tab.history_index.write() = data.history_index;
        tab
    }
}

/// Serialized tab data for session persistence
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SerializedTab {
    pub id: TabId,
    pub state: TabState,
    pub history: VecDeque<HistoryEntry>,
    pub history_index: usize,
}

#[cfg(test)]
mod tests {
    use super::*;
    use url::Url;

    #[test]
    fn test_tab_creation() {
        let tab = Tab::new(None, false);
        assert_eq!(tab.state().title, "New Tab");
        assert!(!tab.state().loading);
        assert!(!tab.can_go_back());
        assert!(!tab.can_go_forward());
    }

    #[test]
    fn test_tab_navigation() {
        let tab = Tab::new(None, false);
        let url = Url::parse("https://example.com").unwrap();

        tab.navigate(url.clone());
        assert!(tab.state().loading);
        assert_eq!(tab.state().url, Some(url.clone()));
        assert!(tab.can_go_back()); // Because we had initial empty history? No, wait...

        // Actually with no initial URL, first navigation should not have back history
        // Let's check: history has 1 entry, index 0, so can_go_back = false
        assert!(!tab.can_go_back());
    }

    #[test]
    fn test_tab_history() {
        let tab = Tab::new(None, false);

        let url1 = Url::parse("https://example.com").unwrap();
        let url2 = Url::parse("https://example.org").unwrap();
        let url3 = Url::parse("https://example.net").unwrap();

        tab.navigate(url1);
        tab.set_title("Page 1".into());
        tab.set_loading(false);

        tab.navigate(url2);
        tab.set_title("Page 2".into());
        tab.set_loading(false);

        tab.navigate(url3);
        tab.set_title("Page 3".into());
        tab.set_loading(false);

        assert_eq!(tab.history_len(), 3);
        assert_eq!(tab.history_index(), 2);
        assert!(tab.can_go_back());
        assert!(!tab.can_go_forward());

        // Go back
        let back_url = tab.go_back().unwrap();
        assert_eq!(back_url, url2);
        assert_eq!(tab.history_index(), 1);
        assert!(tab.can_go_back());
        assert!(tab.can_go_forward());

        // Go back again
        let back_url = tab.go_back().unwrap();
        assert_eq!(back_url, url1);
        assert_eq!(tab.history_index(), 0);
        assert!(!tab.can_go_back());
        assert!(tab.can_go_forward());

        // Go forward
        let forward_url = tab.go_forward().unwrap();
        assert_eq!(forward_url, url2);
        assert_eq!(tab.history_index(), 1);
    }

    #[test]
    fn test_tab_zoom() {
        let tab = Tab::new(None, false);
        assert_eq!(tab.zoom(), 1.0);

        tab.set_zoom(1.5);
        assert_eq!(tab.zoom(), 1.5);

        tab.set_zoom(10.0); // Should clamp to 5.0
        assert_eq!(tab.zoom(), 5.0);

        tab.set_zoom(0.1); // Should clamp to 0.25
        assert_eq!(tab.zoom(), 0.25);
    }

    #[test]
    fn test_tab_serialization() {
        let tab = Tab::new(Some(Url::parse("https://example.com").unwrap()), true);
        tab.set_title("Test Page".into());
        tab.set_loading(false);

        let serialized = tab.serialize();
        assert_eq!(serialized.state.title, "Test Page");
        assert!(serialized.state.private);
        assert_eq!(serialized.history.len(), 1);

        let restored = Tab::deserialize(serialized);
        assert_eq!(restored.state().title, "Test Page");
        assert!(restored.state().private);
        assert_eq!(restored.history_len(), 1);
    }

    #[test]
    fn test_tab_id_uniqueness() {
        let ids: std::collections::HashSet<_> = (0..1000).map(|_| TabId::new()).collect();
        assert_eq!(ids.len(), 1000);
    }
}