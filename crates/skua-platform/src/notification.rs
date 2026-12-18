//! Notification abstraction

use std::time::Duration;
use crate::error::{PlatformError, PlatformResult};

/// Notification urgency level
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Urgency {
    #[default]
    Low,
    Normal,
    Critical,
}

/// Notification action button
#[derive(Debug, Clone)]
pub struct NotificationAction {
    pub id: String,
    pub label: String,
}

/// Notification builder
#[derive(Debug, Clone, Default)]
pub struct NotificationBuilder {
    pub summary: String,
    pub body: Option<String>,
    pub icon: Option<String>,
    pub urgency: Urgency,
    pub timeout: Option<Duration>,
    pub actions: Vec<NotificationAction>,
    pub category: Option<String>,
    pub hints: std::collections::HashMap<String, String>,
}

impl NotificationBuilder {
    pub fn new(summary: impl Into<String>) -> Self {
        Self {
            summary: summary.into(),
            ..Default::default()
        }
    }

    pub fn body(mut self, body: impl Into<String>) -> Self {
        self.body = Some(body.into());
        self
    }

    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn urgency(mut self, urgency: Urgency) -> Self {
        self.urgency = urgency;
        self
    }

    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = Some(timeout);
        self
    }

    pub fn action(mut self, id: impl Into<String>, label: impl Into<String>) -> Self {
        self.actions.push(NotificationAction {
            id: id.into(),
            label: label.into(),
        });
        self
    }

    pub fn category(mut self, category: impl Into<String>) -> Self {
        self.category = Some(category.into());
        self
    }

    pub fn hint(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.hints.insert(key.into(), value.into());
        self
    }

    pub fn build(self) -> Notification {
        Notification {
            summary: self.summary,
            body: self.body,
            icon: self.icon,
            urgency: self.urgency,
            timeout: self.timeout,
            actions: self.actions,
            category: self.category,
            hints: self.hints,
        }
    }
}

/// Notification representation
#[derive(Debug, Clone)]
pub struct Notification {
    pub summary: String,
    pub body: Option<String>,
    pub icon: Option<String>,
    pub urgency: Urgency,
    pub timeout: Option<Duration>,
    pub actions: Vec<NotificationAction>,
    pub category: Option<String>,
    pub hints: std::collections::HashMap<String, String>,
}

/// Notification provider trait
pub trait NotificationProvider: Send + Sync {
    /// Send a notification
    fn send(&self, notification: Notification) -> PlatformResult<()>;

    /// Get server capabilities
    fn capabilities(&self) -> NotificationCapabilities;

    /// Close a notification by ID (if supported)
    fn close(&self, _id: &str) -> PlatformResult<()> {
        Err(PlatformError::Notification("Close not supported".into()))
    }
}

/// Notification server capabilities
#[derive(Debug, Clone, Default)]
pub struct NotificationCapabilities {
    pub actions: bool,
    pub body: bool,
    pub icon_static: bool,
    pub icon_dynamic: bool,
    pub sound: bool,
    pub append: bool,
    pub private: bool,
    pub respect_timeout: bool,
    pub close: bool,
}

/// Create default notification provider for current platform
pub fn create_notification_provider() -> PlatformResult<Box<dyn NotificationProvider>> {
    super::create_notification_provider()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_notification_builder() {
        let notification = NotificationBuilder::new("Test")
            .body("Test body")
            .urgency(Urgency::Normal)
            .timeout(Duration::from_secs(5))
            .action("ok", "OK")
            .action("cancel", "Cancel")
            .build();

        assert_eq!(notification.summary, "Test");
        assert_eq!(notification.body, Some("Test body".into()));
        assert_eq!(notification.urgency, Urgency::Normal);
        assert_eq!(notification.timeout, Some(Duration::from_secs(5)));
        assert_eq!(notification.actions.len(), 2);
    }
}