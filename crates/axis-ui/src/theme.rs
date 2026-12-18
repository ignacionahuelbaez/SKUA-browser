//! Theme system for SKUA Browser UI
//!
//! Provides light/dark themes and customization for egui.

use egui::{Color32, Visuals, Style, FontDefinitions, FontFamily, TextStyle, Rounding, Stroke};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tracing::debug;

use crate::{UiError, UiResult};

/// Theme mode
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    Light,
    Dark,
    System,
}

/// Theme configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThemeConfig {
    pub mode: ThemeMode,
    pub custom_name: Option<String>,
    pub accent_color: Option<String>, // Hex color
    pub font_size: f32,
    pub font_family: String,
    pub compact_mode: bool,
    pub corner_radius: f32,
}

impl Default for ThemeConfig {
    fn default() -> Self {
        Self {
            mode: ThemeMode::System,
            custom_name: None,
            accent_color: None,
            font_size: 13.0,
            font_family: "system-ui".into(),
            compact_mode: false,
            corner_radius: 4.0,
        }
    }
}

/// Theme manager
pub struct Theme {
    config: ThemeConfig,
    visuals: Visuals,
    style: Style,
}

impl Theme {
    /// Create a new theme with default configuration
    pub fn new() -> Self {
        let config = ThemeConfig::default();
        let (visuals, style) = Self::build_theme(&config);
        Self { config, visuals, style }
    }

    /// Create theme from configuration
    pub fn from_config(config: ThemeConfig) -> Self {
        let (visuals, style) = Self::build_theme(&config);
        Self { config, visuals, style }
    }

    /// Build egui visuals and style from config
    fn build_theme(config: &ThemeConfig) -> (Visuals, Style) {
        let mut visuals = match config.mode {
            ThemeMode::Light => Visuals::light(),
            ThemeMode::Dark => Visuals::dark(),
            ThemeMode::System => {
                // Detect system theme (would need platform integration)
                // For now, default to dark
                Visuals::dark()
            }
        };

        // Apply accent color if set
        if let Some(accent) = &config.accent_color {
            if let Ok(color) = Color32::from_hex(accent) {
                visuals.hyperlink_color = color;
                visuals.selection.bg_fill = color.linear_multiply(0.3);
                visuals.selection.stroke = Stroke::new(1.0, color);
                visuals.widgets.active.bg_fill = color.linear_multiply(0.2);
                visuals.widgets.hovered.bg_fill = color.linear_multiply(0.15);
            }
        }

        // Build style
        let mut style = Style::default();

        // Text styles
        style.text_styles = [
            (TextStyle::Heading, FontDefinition::new(config.font_size * 1.5, FontFamily::Proportional)),
            (TextStyle::Body, FontDefinition::new(config.font_size, FontFamily::Proportional)),
            (TextStyle::Monospace, FontDefinition::new(config.font_size, FontFamily::Monospace)),
            (TextStyle::Button, FontDefinition::new(config.font_size, FontFamily::Proportional)),
            (TextStyle::Small, FontDefinition::new(config.font_size * 0.85, FontFamily::Proportional)),
        ].into();

        // Spacing
        style.spacing.item_spacing = egui::vec2(8.0, 4.0);
        style.spacing.window_margin = egui::Margin::same(8);
        style.spacing.button_padding = egui::vec2(10.0, 6.0);
        style.spacing.menu_margin = egui::Margin::same(4);

        // Corner radius
        let radius = Rounding::same(config.corner_radius);
        style.visuals.widgets.noninteractive.corner_radius = radius;
        style.visuals.widgets.inactive.corner_radius = radius;
        style.visuals.widgets.hovered.corner_radius = radius;
        style.visuals.widgets.active.corner_radius = radius;
        style.visuals.widgets.open.corner_radius = radius;

        // Compact mode adjustments
        if config.compact_mode {
            style.spacing.item_spacing = egui::vec2(4.0, 2.0);
            style.spacing.button_padding = egui::vec2(6.0, 3.0);
            style.text_styles.get_mut(&TextStyle::Body).unwrap().size *= 0.9;
        }

        debug!("Built theme: mode={:?}, accent={:?}", config.mode, config.accent_color);

        (visuals, style)
    }

    /// Get current visuals
    pub fn visuals(&self) -> &Visuals {
        &self.visuals
    }

    /// Get current style
    pub fn style(&self) -> &Style {
        &self.style
    }

    /// Get mutable visuals (for runtime changes)
    pub fn visuals_mut(&mut self) -> &mut Visuals {
        &mut self.visuals
    }

    /// Get mutable style
    pub fn style_mut(&mut self) -> &mut Style {
        &mut self.style
    }

    /// Update theme configuration
    pub fn set_config(&mut self, config: ThemeConfig) {
        self.config = config.clone();
        let (visuals, style) = Self::build_theme(&config);
        self.visuals = visuals;
        self.style = style;
    }

    /// Get current config
    pub fn config(&self) -> &ThemeConfig {
        &self.config
    }

    /// Apply theme to egui context
    pub fn apply(&self, ctx: &egui::Context) {
        ctx.set_visuals(self.visuals.clone());
        ctx.set_style(self.style.clone());
    }

    /// Get font definitions
    pub fn font_definitions(&self) -> FontDefinitions {
        let mut fonts = FontDefinitions::default();

        // Add system font as default
        fonts.families.entry(FontFamily::Proportional).or_default()
            .insert(0, self.config.font_family.clone());

        fonts.families.entry(FontFamily::Monospace).or_default()
            .insert(0, "monospace".into());

        fonts
    }

    /// Create a custom theme variant
    pub fn with_accent(mut self, accent_hex: &str) -> UiResult<Self> {
        Color32::from_hex(accent_hex)
            .map_err(|e| UiError::Theme(format!("Invalid accent color: {}", e)))?;
        self.config.accent_color = Some(accent_hex.to_string());
        let (visuals, style) = Self::build_theme(&self.config);
        self.visuals = visuals;
        self.style = style;
        Ok(self)
    }

    /// Toggle dark/light mode
    pub fn toggle_mode(&mut self) {
        self.config.mode = match self.config.mode {
            ThemeMode::Light => ThemeMode::Dark,
            ThemeMode::Dark => ThemeMode::Light,
            ThemeMode::System => ThemeMode::Dark, // Default to dark when toggling
        };
        let (visuals, style) = Self::build_theme(&self.config);
        self.visuals = visuals;
        self.style = style;
    }
}

impl Default for Theme {
    fn default() -> Self {
        Self::new()
    }
}

/// Predefined theme presets
impl Theme {
    /// Default dark theme
    pub fn dark() -> Self {
        Self::from_config(ThemeConfig {
            mode: ThemeMode::Dark,
            ..Default::default()
        })
    }

    /// Default light theme
    pub fn light() -> Self {
        Self::from_config(ThemeConfig {
            mode: ThemeMode::Light,
            ..Default::default()
        })
    }

    /// High contrast theme
    pub fn high_contrast() -> Self {
        let mut theme = Self::dark();
        theme.config.accent_color = Some("#00FFFF".into()); // Cyan
        let (visuals, style) = Self::build_theme(&theme.config);
        theme.visuals = visuals;
        theme.style = style;
        theme
    }

    /// Solarized-like theme
    pub fn solarized() -> Self {
        let mut theme = Self::light();
        theme.config.accent_color = Some("#268BD2".into()); // Blue
        let (visuals, style) = Self::build_theme(&theme.config);
        theme.visuals = visuals;
        theme.style = style;
        theme
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_theme_creation() {
        let theme = Theme::new();
        assert_eq!(theme.config().mode, ThemeMode::System);
    }

    #[test]
    fn test_theme_dark_light() {
        let dark = Theme::dark();
        assert_eq!(dark.config().mode, ThemeMode::Dark);

        let light = Theme::light();
        assert_eq!(light.config().mode, ThemeMode::Light);
    }

    #[test]
    fn test_theme_accent() {
        let theme = Theme::new().with_accent("#FF0000").unwrap();
        assert_eq!(theme.config().accent_color, Some("#FF0000".into()));
    }

    #[test]
    fn test_theme_toggle() {
        let mut theme = Theme::light();
        assert_eq!(theme.config().mode, ThemeMode::Light);
        theme.toggle_mode();
        assert_eq!(theme.config().mode, ThemeMode::Dark);
    }
}