//! IPC (Inter-Process Communication) for Servo
//!
//! Handles communication between the browser UI process and
//! Servo's content processes.

use std::collections::HashMap;
use std::sync::Arc;
use parking_lot::RwLock;
use uuid::Uuid;
use serde::{Deserialize, Serialize};
use tracing::{debug, trace};
use tokio::sync::mpsc;

/// IPC message between UI and content processes
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IpcMessage {
    pub id: Uuid,
    pub channel: String,
    pub method: String,
    pub params: serde_json::Value,
    pub response_tx: Option<mpsc::UnboundedSender<IpcResponse>>,
}

/// IPC response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IpcResponse {
    pub id: Uuid,
    pub success: bool,
    pub result: Option<serde_json::Value>,
    pub error: Option<String>,
}

/// IPC channel for communication
pub struct IpcChannel {
    sender: mpsc::UnboundedSender<IpcMessage>,
    receivers: Arc<RwLock<HashMap<String, Vec<mpsc::UnboundedSender<IpcMessage>>>>>,
}

impl IpcChannel {
    pub fn new() -> (Self, mpsc::UnboundedReceiver<IpcMessage>) {
        let (tx, rx) = mpsc::unbounded_channel();
        let channel = Self {
            sender: tx,
            receivers: Arc::new(RwLock::new(HashMap::new())),
        };
        (channel, rx)
    }

    /// Send a message
    pub fn send(&self, message: IpcMessage) -> Result<(), mpsc::error::SendError<IpcMessage>> {
        self.sender.send(message)
    }

    /// Subscribe to a channel
    pub fn subscribe(&self, channel: &str) -> mpsc::UnboundedReceiver<IpcMessage> {
        let (tx, rx) = mpsc::unbounded_channel();
        self.receivers.write().entry(channel.to_string()).or_default().push(tx);
        rx
    }

    /// Broadcast to all subscribers of a channel
    pub fn broadcast(&self, channel: &str, message: IpcMessage) {
        if let Some(senders) = self.receivers.read().get(channel) {
            for sender in senders {
                let _ = sender.send(message.clone());
            }
        }
    }
}

impl Default for IpcChannel {
    fn default() -> Self {
        let (channel, _rx) = Self::new();
        channel
    }
}

/// IPC handler trait
#[async_trait::async_trait]
pub trait IpcHandler: Send + Sync {
    async fn handle(&self, message: IpcMessage) -> IpcResponse;
}

/// Standard IPC channels
pub mod channels {
    pub const NAVIGATION: &str = "navigation";
    pub const DOM: &str = "dom";
    pub const CONSOLE: &str = "console";
    pub const NETWORK: &str = "network";
    pub const STORAGE: &str = "storage";
    pub const PERMISSIONS: &str = "permissions";
    pub const CLIPBOARD: &str = "clipboard";
    pub const FILE_SYSTEM: &str = "file_system";
    pub const DEVTOOLS: &str = "devtools";
}

/// Standard IPC methods
pub mod methods {
    // Navigation
    pub const NAVIGATE: &str = "navigate";
    pub const GO_BACK: &str = "go_back";
    pub const GO_FORWARD: &str = "go_forward";
    pub const RELOAD: &str = "reload";
    pub const STOP: &str = "stop";

    // DOM
    pub const EVALUATE_SCRIPT: &str = "evaluate_script";
    pub const GET_DOCUMENT: &str = "get_document";
    pub const QUERY_SELECTOR: &str = "query_selector";

    // Console
    pub const LOG: &str = "log";

    // Network
    pub const FETCH: &str = "fetch";
    pub const SET_REQUEST_HEADERS: &str = "set_request_headers";

    // Storage
    pub const GET_LOCAL_STORAGE: &str = "get_local_storage";
    pub const SET_LOCAL_STORAGE: &str = "set_local_storage";
    pub const CLEAR_STORAGE: &str = "clear_storage";

    // Permissions
    pub const REQUEST_PERMISSION: &str = "request_permission";
    pub const CHECK_PERMISSION: &str = "check_permission";

    // Clipboard
    pub const READ_CLIPBOARD: &str = "read_clipboard";
    pub const WRITE_CLIPBOARD: &str = "write_clipboard";

    // File System
    pub const SHOW_OPEN_DIALOG: &str = "show_open_dialog";
    pub const SHOW_SAVE_DIALOG: &str = "show_save_dialog";

    // DevTools
    pub const ATTACH: &str = "attach";
    pub const DETACH: &str = "detach";
    pub const INSPECT_ELEMENT: &str = "inspect_element";
}

/// Create a standard navigation IPC message
pub fn create_navigation_message(method: &str, url: &str) -> IpcMessage {
    IpcMessage {
        id: Uuid::new_v4(),
        channel: channels::NAVIGATION.to_string(),
        method: method.to_string(),
        params: serde_json::json!({ "url": url }),
        response_tx: None,
    }
}

/// Create a script evaluation IPC message
pub fn create_eval_message(script: &str) -> IpcMessage {
    IpcMessage {
        id: Uuid::new_v4(),
        channel: channels::DOM.to_string(),
        method: methods::EVALUATE_SCRIPT.to_string(),
        params: serde_json::json!({ "script": script }),
        response_tx: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ipc_channel() {
        let (channel, mut rx) = IpcChannel::new();

        let msg = IpcMessage {
            id: Uuid::new_v4(),
            channel: "test".into(),
            method: "test_method".into(),
            params: serde_json::json!({}),
            response_tx: None,
        };

        channel.send(msg.clone()).unwrap();

        let received = rx.blocking_recv().unwrap();
        assert_eq!(received.channel, "test");
        assert_eq!(received.method, "test_method");
    }

    #[test]
    fn test_ipc_subscribe() {
        let (channel, _rx) = IpcChannel::new();
        let mut sub = channel.subscribe("test");

        let msg = IpcMessage {
            id: Uuid::new_v4(),
            channel: "test".into(),
            method: "broadcast".into(),
            params: serde_json::json!({}),
            response_tx: None,
        };

        channel.broadcast("test", msg.clone());

        let received = sub.blocking_recv().unwrap();
        assert_eq!(received.method, "broadcast");
    }

    #[test]
    fn test_create_messages() {
        let nav = create_navigation_message("navigate", "https://example.com");
        assert_eq!(nav.channel, channels::NAVIGATION);
        assert_eq!(nav.method, "navigate");

        let eval = create_eval_message("console.log('test')");
        assert_eq!(eval.channel, channels::DOM);
        assert_eq!(eval.method, methods::EVALUATE_SCRIPT);
    }
}