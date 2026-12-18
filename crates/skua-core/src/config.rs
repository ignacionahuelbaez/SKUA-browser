//! Configuration system for SKUA Browser
//!
//! Uses figment for multi-source configuration (TOML files, environment variables, CLI args).
//! Provides typed, validated configuration with hot-reload support.

use std::path::PathBuf;
use figment::{Figment, providers::{Toml, Env, Format}};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use tracing::{info, warn};
use dirs;
use toml;

/// Configuration errors
#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("Failed to load configuration: {0}")]
    Load(figment::Error),

    #[error("Configuration validation failed: {0}")]
    Validation(String),

    #[error("Config directory not found")]
    ConfigDirNotFound,

    #[error("Failed to create config directory: {0}")]
    CreateDir(std::io::Error),

    #[error("Failed to write config file: {0}")]
    WriteConfig(std::io::Error),
}

/// Main browser configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct BrowserConfig {
    /// General settings
    pub general: GeneralConfig,

    /// Privacy and security settings
    pub privacy: PrivacyConfig,

    /// Appearance settings
    pub appearance: AppearanceConfig,

    /// Network settings
    pub network: NetworkConfig,

    /// Developer settings
    pub developer: DeveloperConfig,
}

/// General browser behavior
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct GeneralConfig {
    /// Homepage URL
    pub homepage: String,

    /// Restore previous session on startup
    pub restore_session: bool,

    /// Default zoom level (1.0 = 100%)
    pub default_zoom: f32,

    /// Enable JavaScript globally
    pub enable_javascript: bool,

    /// Custom user agent string (None = default)
    pub user_agent: Option<String>,

    /// Language preference (BCP 47)
    pub language: String,

    /// Startup behavior
    pub startup: StartupBehavior,
}

/// Startup behavior options
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StartupBehavior {
    /// Open homepage
    Homepage,
    /// Restore previous session
    RestoreSession,
    /// Open new tab page
    NewTab,
    /// Open specific URLs
    CustomUrls,
}

impl Default for StartupBehavior {
    fn default() -> Self {
        StartupBehavior::Homepage
    }
}

/// Privacy and security configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct PrivacyConfig {
    /// Block third-party cookies
    pub block_third_party_cookies: bool,

    /// Block known trackers (EasyList)
    pub block_trackers: bool,

    /// Enable fingerprinting protection
    pub fingerprinting_protection: bool,

    /// HTTPS-only mode
    pub https_only: bool,

    /// Send Do Not Track header
    pub do_not_track: bool,

    /// Clear data on exit
    pub clear_on_exit: ClearOnExitConfig,

    /// Search engine
    pub search_engine: SearchEngineConfig,
}

/// Data to clear on exit
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ClearOnExitConfig {
    pub history: bool,
    pub cookies: bool,
    pub cache: bool,
    pub downloads: bool,
    pub form_data: bool,
}

impl Default for ClearOnExitConfig {
    fn default() -> Self {
        Self {
            history: false,
            cookies: false,
            cache: false,
            downloads: false,
            form_data: false,
        }
    }
}

/// Search engine configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct SearchEngineConfig {
    pub default: String,
    pub engines: Vec<SearchEngine>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchEngine {
    pub name: String,
    pub keyword: String,
    pub url_template: String,
    pub suggest_url: Option<String>,
}

impl Default for SearchEngineConfig {
    fn default() -> Self {
        Self {
            default: "duckduckgo".into(),
            engines: vec![
                SearchEngine {
                    name: "DuckDuckGo".into(),
                    keyword: "ddg".into(),
                    url_template: "https://duckduckgo.com/?q={query}".into(),
                    suggest_url: Some("https://duckduckgo.com/ac/?q={query}".into()),
                },
                SearchEngine {
                    name: "Google".into(),
                    keyword: "g".into(),
                    url_template: "https://www.google.com/search?q={query}".into(),
                    suggest_url: Some("https://suggestqueries.google.com/complete/search?client=chrome&q={query}".into()),
                },
                SearchEngine {
                    name: "Brave".into(),
                    keyword: "brave".into(),
                    url_template: "https://search.brave.com/search?q={query}".into(),
                    suggest_url: None,
                },
            ],
        }
    }
}

/// Appearance configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppearanceConfig {
    /// Theme mode
    pub theme: ThemeMode,

    /// Custom theme name (if theme = Custom)
    pub custom_theme: Option<String>,

    /// Show bookmarks bar
    pub show_bookmarks_bar: bool,

    /// Compact mode (denser UI)
    pub compact_mode: bool,

    /// Font size for UI (points)
    pub ui_font_size: f32,

    /// Font family for UI
    pub ui_font_family: String,

    /// Page zoom default
    pub default_page_zoom: f32,
}

/// Theme mode
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    Light,
    Dark,
    System,
    Custom,
}

impl Default for ThemeMode {
    fn default() -> Self {
        ThemeMode::System
    }
}

/// Network configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct NetworkConfig {
    /// Proxy settings
    pub proxy: ProxyConfig,

    /// DNS over HTTPS
    pub doh: DohConfig,

    /// Connection timeout (seconds)
    pub timeout_seconds: u64,

    /// Max concurrent connections per host
    pub max_connections_per_host: usize,
}

/// Proxy configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum ProxyConfig {
    None,
    System,
    Manual {
        http: Option<String>,
        https: Option<String>,
        socks: Option<String>,
        no_proxy: Vec<String>,
    },
    Pac { url: String },
}

impl Default for ProxyConfig {
    fn default() -> Self {
        ProxyConfig::System
    }
}

/// DNS over HTTPS configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct DohConfig {
    pub enabled: bool,
    pub provider: DohProvider,
    pub custom_url: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DohProvider {
    Cloudflare,
    Google,
    Nextdns,
    Custom,
}

impl Default for DohConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            provider: DohProvider::Cloudflare,
            custom_url: None,
        }
    }
}

/// Developer tools configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct DeveloperConfig {
    /// Enable DevTools (F12)
    pub enable_devtools: bool,

    /// Remote debugging port (0 = disabled)
    pub remote_debugging_port: u16,

    /// Log level for console
    pub console_log_level: ConsoleLogLevel,

    /// Enable experimental features
    pub experimental_features: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ConsoleLogLevel {
    Error,
    Warn,
    Info,
    Debug,
    Trace,
}

impl Default for ConsoleLogLevel {
    fn default() -> Self {
        ConsoleLogLevel::Warn
    }
}

impl Default for DeveloperConfig {
    fn default() -> Self {
        Self {
            enable_devtools: true,
            remote_debugging_port: 0,
            console_log_level: ConsoleLogLevel::Warn,
            experimental_features: false,
        }
    }
}

// Implement Default for all config structs
impl Default for GeneralConfig {
    fn default() -> Self {
        Self {
            homepage: "https://duckduckgo.com".into(),
            restore_session: true,
            default_zoom: 1.0,
            enable_javascript: true,
            user_agent: None,
            language: "en-US".into(),
            startup: StartupBehavior::default(),
        }
    }
}

impl Default for PrivacyConfig {
    fn default() -> Self {
        Self {
            block_third_party_cookies: true,
            block_trackers: true,
            fingerprinting_protection: true,
            https_only: false,
            do_not_track: true,
            clear_on_exit: ClearOnExitConfig::default(),
            search_engine: SearchEngineConfig::default(),
        }
    }
}

impl Default for AppearanceConfig {
    fn default() -> Self {
        Self {
            theme: ThemeMode::default(),
            custom_theme: None,
            show_bookmarks_bar: false,
            compact_mode: false,
            ui_font_size: 13.0,
            ui_font_family: "system-ui".into(),
            default_page_zoom: 1.0,
        }
    }
}

impl Default for NetworkConfig {
    fn default() -> Self {
        Self {
            proxy: ProxyConfig::default(),
            doh: DohConfig::default(),
            timeout_seconds: 30,
            max_connections_per_host: 6,
        }
    }
}

impl Default for BrowserConfig {
    fn default() -> Self {
        Self {
            general: GeneralConfig::default(),
            privacy: PrivacyConfig::default(),
            appearance: AppearanceConfig::default(),
            network: NetworkConfig::default(),
            developer: DeveloperConfig::default(),
        }
    }
}

/// Configuration manager with hot-reload support
pub struct ConfigManager {
    config: parking_lot::RwLock<BrowserConfig>,
    config_path: PathBuf,
    figment: Figment,
}

impl ConfigManager {
    /// Create a new configuration manager
    pub fn new() -> Result<Self, ConfigError> {
        let config_dir = Self::config_dir()?;
        let config_path = config_dir.join("settings.toml");

        // Create figment with layered sources (priority: CLI > Env > Local > Default)
        let figment = Figment::new()
            .merge(Toml::file(config_dir.join("settings.default.toml")).nested())
            .merge(Toml::file(&config_path).nested())
            .merge(Env::prefixed("SKUA_").split("_").global());

        let config: BrowserConfig = figment
            .clone()
            .extract()
            .map_err(ConfigError::Load)?;

        info!("Configuration loaded from: {}", config_path.display());

        Ok(Self {
            config: parking_lot::RwLock::new(config),
            config_path,
            figment,
        })
    }

    /// Get the configuration directory
    fn config_dir() -> Result<PathBuf, ConfigError> {
        dirs::config_dir()
            .map(|d| d.join("skua-browser"))
            .ok_or(ConfigError::ConfigDirNotFound)
    }

    /// Get current configuration (read lock)
    pub fn get(&self) -> parking_lot::RwLockReadGuard<'_, BrowserConfig> {
        self.config.read()
    }

    /// Get mutable configuration (write lock)
    pub fn get_mut(&self) -> parking_lot::RwLockWriteGuard<'_, BrowserConfig> {
        self.config.write()
    }

    /// Reload configuration from disk
    pub fn reload(&self) -> Result<(), ConfigError> {
        let new_config: BrowserConfig = self.figment
            .clone()
            .extract()
            .map_err(ConfigError::Load)?;

        *self.config.write() = new_config;
        info!("Configuration reloaded");
        Ok(())
    }

    /// Save current configuration to disk
    pub fn save(&self) -> Result<(), ConfigError> {
        let config = self.config.read();
        let toml = toml::to_string_pretty(&*config)
            .map_err(|e| ConfigError::Validation(e.to_string()))?;

        std::fs::write(&self.config_path, toml)
            .map_err(ConfigError::WriteConfig)?;

        info!("Configuration saved to: {}", self.config_path.display());
        Ok(())
    }

    /// Update a specific setting and persist
    pub fn set<F>(&self, f: F) -> Result<(), ConfigError>
    where
        F: FnOnce(&mut BrowserConfig),
    {
        f(&mut self.config.write());
        self.save()
    }

    /// Get config file path
    pub fn config_path(&self) -> &PathBuf {
        &self.config_path
    }
}

impl Default for ConfigManager {
    fn default() -> Self {
        Self::new().expect("Failed to create default config manager")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_default_config() {
        let config = BrowserConfig::default();
        assert_eq!(config.general.homepage, "https://duckduckgo.com");
        assert!(config.privacy.block_trackers);
        assert_eq!(config.appearance.theme, ThemeMode::System);
    }

    #[test]
    fn test_config_serialization() {
        let config = BrowserConfig::default();
        let toml = toml::to_string_pretty(&config).unwrap();
        assert!(toml.contains("homepage"));
        assert!(toml.contains("block_trackers"));

        let parsed: BrowserConfig = toml::from_str(&toml).unwrap();
        assert_eq!(parsed.general.homepage, config.general.homepage);
    }

    #[test]
    fn test_theme_mode_serialization() {
        assert_eq!(toml::to_string(&ThemeMode::Light).unwrap(), "\"light\"");
        assert_eq!(toml::to_string(&ThemeMode::Dark).unwrap(), "\"dark\"");
        assert_eq!(toml::to_string(&ThemeMode::System).unwrap(), "\"system\"");
    }

    #[test]
    fn test_proxy_config_serialization() {
        let proxy = ProxyConfig::System;
        let toml = toml::to_string(&proxy).unwrap();
        assert!(toml.contains("system"));

        let proxy = ProxyConfig::Manual {
            http: Some("http://proxy:8080".into()),
            https: None,
            socks: None,
            no_proxy: vec!["localhost".into()],
        };
        let toml = toml::to_string(&proxy).unwrap();
        assert!(toml.contains("http://proxy:8080"));
        assert!(toml.contains("localhost"));
    }
}