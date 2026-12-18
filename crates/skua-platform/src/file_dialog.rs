//! File dialog abstraction

use std::path::PathBuf;
use crate::error::{PlatformError, PlatformResult};

/// File dialog options
#[derive(Debug, Clone, Default)]
pub struct FileDialogOptions {
    pub title: String,
    pub directory: Option<PathBuf>,
    pub file_name: Option<String>,
    pub filters: Vec<FileFilter>,
    pub allow_multiple: bool,
    pub can_create_directories: bool,
    pub show_hidden: bool,
}

/// File filter for dialogs
#[derive(Debug, Clone)]
pub struct FileFilter {
    pub name: String,
    pub extensions: Vec<String>,
}

impl FileFilter {
    pub fn new(name: impl Into<String>, extensions: Vec<impl Into<String>>) -> Self {
        Self {
            name: name.into(),
            extensions: extensions.into_iter().map(|e| e.into()).collect(),
        }
    }
}

/// File dialog result
#[derive(Debug, Clone)]
pub enum FileDialogResult {
    Files(Vec<PathBuf>),
    Folder(PathBuf),
    Cancelled,
}

/// File dialog trait
pub trait FileDialog: Send + Sync {
    /// Show open file dialog
    fn open_file(&self, options: FileDialogOptions) -> PlatformResult<FileDialogResult>;

    /// Show save file dialog
    fn save_file(&self, options: FileDialogOptions) -> PlatformResult<FileDialogResult>;

    /// Show folder selection dialog
    fn select_folder(&self, options: FileDialogOptions) -> PlatformResult<FileDialogResult>;
}

/// Create default file dialog for current platform
pub fn create_file_dialog() -> PlatformResult<Box<dyn FileDialog>> {
    super::create_file_dialog()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_file_filter() {
        let filter = FileFilter::new("Images", vec!["png", "jpg", "jpeg", "gif", "webp"]);
        assert_eq!(filter.name, "Images");
        assert_eq!(filter.extensions.len(), 5);
    }

    #[test]
    fn test_file_dialog_options() {
        let options = FileDialogOptions {
            title: "Open File".into(),
            directory: Some(PathBuf::from("/home/user")),
            filters: vec![
                FileFilter::new("Rust files", vec!["rs"]),
                FileFilter::new("All files", vec!["*"]),
            ],
            allow_multiple: true,
            ..Default::default()
        };
        assert_eq!(options.filters.len(), 2);
        assert!(options.allow_multiple);
    }
}