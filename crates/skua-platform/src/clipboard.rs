//! Clipboard abstraction

use crate::error::{PlatformError, PlatformResult};

/// Clipboard provider trait
pub trait ClipboardProvider: Send + Sync {
    /// Read text from clipboard
    fn read_text(&self) -> PlatformResult<String>;

    /// Write text to clipboard
    fn write_text(&self, text: &str) -> PlatformResult<()>;

    /// Read HTML from clipboard (if available)
    fn read_html(&self) -> PlatformResult<Option<String>> {
        Err(PlatformError::Clipboard("HTML clipboard not supported".into()))
    }

    /// Write HTML to clipboard (if available)
    fn write_html(&self, html: &str, plain_text: &str) -> PlatformResult<()> {
        Err(PlatformError::Clipboard("HTML clipboard not supported".into()))
    }

    /// Check if clipboard has text
    fn has_text(&self) -> bool {
        self.read_text().is_ok()
    }

    /// Clear clipboard
    fn clear(&self) -> PlatformResult<()> {
        self.write_text("")
    }
}

/// High-level clipboard interface
pub struct Clipboard {
    provider: Box<dyn ClipboardProvider>,
}

impl Clipboard {
    pub fn new(provider: Box<dyn ClipboardProvider>) -> Self {
        Self { provider }
    }

    pub fn read_text(&self) -> PlatformResult<String> {
        self.provider.read_text()
    }

    pub fn write_text(&self, text: &str) -> PlatformResult<()> {
        self.provider.write_text(text)
    }

    pub fn read_html(&self) -> PlatformResult<Option<String>> {
        self.provider.read_html()
    }

    pub fn write_html(&self, html: &str, plain_text: &str) -> PlatformResult<()> {
        self.provider.write_html(html, plain_text)
    }

    pub fn has_text(&self) -> bool {
        self.provider.has_text()
    }

    pub fn clear(&self) -> PlatformResult<()> {
        self.provider.clear()
    }
}

/// Create default clipboard provider for current platform
pub fn create_clipboard() -> PlatformResult<Clipboard> {
    let provider = super::create_clipboard()?;
    Ok(Clipboard::new(provider))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_clipboard_trait_object() {
        // Verify trait object works
        struct MockClipboard;
        impl ClipboardProvider for MockClipboard {
            fn read_text(&self) -> PlatformResult<String> {
                Ok("test".into())
            }
            fn write_text(&self, _: &str) -> PlatformResult<()> {
                Ok(())
            }
        }

        let clipboard = Clipboard::new(Box::new(MockClipboard));
        assert_eq!(clipboard.read_text().unwrap(), "test");
        clipboard.write_text("hello").unwrap();
    }
}