//! Browser chrome (UI chrome) - tabs, address bar, toolbar
//!
//! Implements the main browser UI components using egui.

use std::sync::Arc;
use parking_lot::RwLock;
use egui::{Context, Ui, Vec2, Color32, RichText, FontId, Sense, Response, Id};
use url::Url;
use uuid::Uuid;
use tracing::{debug, trace};

use crate::{UiError, UiResult};
use skua_core::{Browser, Tab, TabId, TabState, NavigationAction};

/// Main chrome component - contains tabs, address bar, toolbar
pub struct Chrome {
    browser: Arc<Browser>,
    theme: Arc<crate::Theme>,
    // UI state
    address_bar_focused: bool,
    address_bar_text: String,
    show_bookmarks_bar: bool,
    // Tab drag state
    dragging_tab: Option<TabId>,
    drag_start_pos: Option<egui::Pos2>,
}

impl Chrome {
    pub fn new(browser: Arc<Browser>, theme: Arc<crate::Theme>) -> Self {
        Self {
            browser,
            theme,
            address_bar_focused: false,
            address_bar_text: String::new(),
            show_bookmarks_bar: false,
            dragging_tab: None,
            drag_start_pos: None,
        }
    }

    /// Render the chrome UI
    pub fn ui(&mut self, ctx: &Context) {
        // Apply theme
        self.theme.apply(ctx);

        // Top chrome area (tabs + toolbar)
        egui::TopBottomPanel::top("chrome_panel")
            .exact_height(self.chrome_height())
            .show(ctx, |ui| {
                self.render_chrome(ui);
            });

        // Bookmarks bar (if enabled)
        if self.show_bookmarks_bar {
            egui::TopBottomPanel::top("bookmarks_bar")
                .exact_height(32.0)
                .show(ctx, |ui| {
                    self.render_bookmarks_bar(ui);
                });
        }

        // Status bar (bottom)
        egui::TopBottomPanel::bottom("status_bar")
            .exact_height(24.0)
            .show(ctx, |ui| {
                self.render_status_bar(ui);
            });
    }

    fn chrome_height(&self) -> f32 {
        // Tabs (32) + Toolbar (40) = 72
        72.0
    }

    fn render_chrome(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            // Window controls (platform-specific would go here)
            self.render_window_controls(ui);

            // Tab bar
            self.render_tab_bar(ui);

            // New tab button
            self.render_new_tab_button(ui);

            ui.separator();

            // Toolbar
            self.render_toolbar(ui);
        });
    }

    fn render_window_controls(&mut self, ui: &mut Ui) {
        // Platform-specific window controls (close, minimize, maximize)
        // For now, just a placeholder
        ui.add_space(8.0);
    }

    fn render_tab_bar(&mut self, ui: &mut Ui) {
        let tabs = self.browser.all_tabs();
        let active_tab_id = self.browser.active_tab_id();

        // Use a horizontal layout for tabs
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;

            for tab in tabs {
                let tab_state = tab.state();
                let is_active = Some(tab_state.id) == active_tab_id;
                let is_pinned = tab_state.pinned;

                self.render_tab(ui, &tab_state, is_active, is_pinned);
            }
        });
    }

    fn render_tab(&mut self, ui: &mut Ui, state: &TabState, is_active: bool, is_pinned: bool) {
        let tab_width = if is_pinned { 36.0 } else { 180.0 };
        let height = 32.0;

        let (rect, response) = ui.allocate_exact_size(
            Vec2::new(tab_width, height),
            Sense::click_and_drag(),
        );

        // Tab background
        let visuals = ui.visuals();
        let bg_color = if is_active {
            visuals.widgets.active.bg_fill
        } else if response.hovered() {
            visuals.widgets.hovered.bg_fill
        } else {
            visuals.widgets.inactive.bg_fill
        };

        ui.painter().rect_filled(
            rect,
            4.0,
            bg_color,
        );

        // Tab content
        if is_pinned {
            // Pinned tab - only favicon
            if let Some(favicon) = &state.favicon {
                // Render favicon (placeholder)
                ui.painter().text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    "★", // Placeholder for favicon
                    FontId::proportional(14.0),
                    visuals.text_color(),
                );
            }
        } else {
            // Normal tab - title + close button
            let title = if state.loading { "Loading..." } else { &state.title };
            let title = if title.len() > 20 { &format!("{}...", &title[..17]) } else { title };

            ui.painter().text(
                rect.left_center() + Vec2::new(12.0, 0.0),
                egui::Align2::LEFT_CENTER,
                title,
                FontId::proportional(12.0),
                visuals.text_color(),
            );

            // Close button (on hover or active)
            if is_active || response.hovered() {
                let close_rect = egui::Rect::from_min_size(
                    rect.right_top() - Vec2::new(24.0, 4.0),
                    Vec2::new(20.0, 20.0),
                );

                let close_response = ui.interact(close_rect, Id::new(("tab_close", state.id)), Sense::click());
                if close_response.clicked() {
                    self.browser.close_tab(state.id);
                }

                // Close icon
                ui.painter().text(
                    close_rect.center(),
                    egui::Align2::CENTER_CENTER,
                    "✕",
                    FontId::proportional(11.0),
                    if close_response.hovered() { Color32::RED } else { visuals.weak_text_color() },
                );
            }
        }

        // Drag to reorder
        if response.drag_started() {
            self.dragging_tab = Some(state.id);
            self.drag_start_pos = response.interact_pointer_pos();
        }

        if response.drag_stopped() {
            self.dragging_tab = None;
            self.drag_start_pos = None;
        }

        // Click to activate
        if response.clicked() && !is_pinned {
            self.browser.set_active_tab(Some(state.id));
        }

        // Context menu
        response.context_menu(|ui| {
            self.render_tab_context_menu(ui, state.id);
        });
    }

    fn render_tab_context_menu(&self, ui: &mut Ui, tab_id: TabId) {
        if ui.button("New Tab").clicked() {
            self.browser.new_tab_active(None, false);
            ui.close_menu();
        }

        if ui.button("Close Tab").clicked() {
            self.browser.close_tab(tab_id);
            ui.close_menu();
        }

        if ui.button("Close Other Tabs").clicked() {
            let tabs = self.browser.all_tabs();
            for tab in tabs {
                if tab.id() != tab_id {
                    self.browser.close_tab(tab.id());
                }
            }
            ui.close_menu();
        }

        if ui.button("Close Tabs to Right").clicked() {
            // Would need tab order tracking
            ui.close_menu();
        }

        ui.separator();

        if ui.button("Duplicate Tab").clicked() {
            if let Some(tab) = self.browser.get_tab(tab_id) {
                let url = tab.state().url.clone();
                self.browser.new_tab_active(url, tab.state().private);
            }
            ui.close_menu();
        }

        if ui.button("Pin Tab").clicked() {
            if let Some(tab) = self.browser.get_tab(tab_id) {
                tab.set_pinned(!tab.state().pinned);
            }
            ui.close_menu();
        }

        if ui.button("Mute Tab").clicked() {
            if let Some(tab) = self.browser.get_tab(tab_id) {
                tab.toggle_mute();
            }
            ui.close_menu();
        }
    }

    fn render_new_tab_button(&mut self, ui: &mut Ui) {
        let response = ui.add_sized([32.0, 32.0], egui::Button::new("+").frame(false));
        if response.clicked() {
            self.browser.new_tab_active(None, false);
        }
        response.on_hover_text("New Tab (Ctrl+T)");
    }

    fn render_toolbar(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            // Navigation buttons
            self.render_nav_buttons(ui);

            ui.add_space(8.0);

            // Address bar
            self.render_address_bar(ui);

            ui.add_space(8.0);

            // Action buttons
            self.render_action_buttons(ui);
        });
    }

    fn render_nav_buttons(&mut self, ui: &mut Ui) {
        let active_tab = self.browser.active_tab();
        let can_go_back = active_tab.as_ref().map(|t| t.can_go_back()).unwrap_or(false);
        let can_go_forward = active_tab.as_ref().map(|t| t.can_go_forward()).unwrap_or(false);

        // Back button
        let back_response = ui.add_enabled(can_go_back, egui::Button::new("←").frame(false).min_size(Vec2::new(32.0, 32.0)));
        if back_response.clicked() {
            if let Some(tab) = active_tab {
                let _ = tokio::spawn({
                    let browser = self.browser.clone();
                    let tab_id = tab.id();
                    async move {
                        browser.navigate_tab(tab_id, NavigationAction::GoBack).await.ok();
                    }
                });
            }
        }
        back_response.on_hover_text("Back (Alt+Left)");

        // Forward button
        let forward_response = ui.add_enabled(can_go_forward, egui::Button::new("→").frame(false).min_size(Vec2::new(32.0, 32.0)));
        if forward_response.clicked() {
            if let Some(tab) = active_tab {
                let _ = tokio::spawn({
                    let browser = self.browser.clone();
                    let tab_id = tab.id();
                    async move {
                        browser.navigate_tab(tab_id, NavigationAction::GoForward).await.ok();
                    }
                });
            }
        }
        forward_response.on_hover_text("Forward (Alt+Right)");

        // Reload button
        let reload_response = ui.add(egui::Button::new("⟳").frame(false).min_size(Vec2::new(32.0, 32.0)));
        if reload_response.clicked() {
            if let Some(tab) = active_tab {
                let _ = tokio::spawn({
                    let browser = self.browser.clone();
                    let tab_id = tab.id();
                    async move {
                        browser.navigate_tab(tab_id, NavigationAction::Reload).await.ok();
                    }
                });
            }
        }
        reload_response.on_hover_text("Reload (Ctrl+R)");

        // Home button
        let home_response = ui.add(egui::Button::new("⌂").frame(false).min_size(Vec2::new(32.0, 32.0)));
        if home_response.clicked() {
            if let Some(tab) = active_tab {
                let _ = tokio::spawn({
                    let browser = self.browser.clone();
                    let tab_id = tab.id();
                    async move {
                        browser.navigate_tab(tab_id, NavigationAction::GoHome).await.ok();
                    }
                });
            }
        }
        home_response.on_hover_text("Home");
    }

    fn render_address_bar(&mut self, ui: &mut Ui) {
        let active_tab = self.browser.active_tab();
        let current_url = active_tab.as_ref().and_then(|t| t.current_url());

        // Update address bar text from current URL if not focused
        if !self.address_bar_focused {
            if let Some(url) = current_url {
                self.address_bar_text = url.to_string();
            }
        }

        let response = ui.add(
            egui::TextEdit::singleline(&mut self.address_bar_text)
                .desired_width(f32::INFINITY)
                .hint_text("Enter URL or search...")
                .font(FontId::proportional(13.0))
        );

        // Handle focus
        if response.gained_focus() {
            self.address_bar_focused = true;
            response.request_focus();
        }

        if response.lost_focus() {
            self.address_bar_focused = false;
        }

        // Handle Enter key
        if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            self.navigate_to_address();
        }

        // Show security indicator
        if let Some(url) = current_url {
            let is_secure = url.scheme() == "https";
            let icon = if is_secure { "🔒" } else { "⚠" };
            let color = if is_secure { Color32::GREEN } else { Color32::YELLOW };

            ui.add_space(4.0);
            ui.label(RichText::new(icon).color(color).size(14.0));
        }
    }

    fn navigate_to_address(&mut self) {
        let input = self.address_bar_text.trim().to_string();
        if input.is_empty() {
            return;
        }

        if let Some(tab) = self.browser.active_tab() {
            let _ = tokio::spawn({
                let browser = self.browser.clone();
                let tab_id = tab.id();
                async move {
                    browser.navigate_tab(tab_id, NavigationAction::LoadUrl(input)).await.ok();
                }
            });
        }

        self.address_bar_focused = false;
    }

    fn render_action_buttons(&mut self, ui: &mut Ui) {
        // Bookmarks button
        let bookmarks_response = ui.add(egui::Button::new("★").frame(false).min_size(Vec2::new(32.0, 32.0)));
        if bookmarks_response.clicked() {
            self.show_bookmarks_bar = !self.show_bookmarks_bar;
        }
        bookmarks_response.on_hover_text("Bookmarks (Ctrl+Shift+B)");

        // Extensions button (placeholder)
        let ext_response = ui.add(egui::Button::new("🧩").frame(false).min_size(Vec2::new(32.0, 32.0)));
        ext_response.on_hover_text("Extensions");

        // Menu button
        let menu_response = ui.add(egui::Button::new("☰").frame(false).min_size(Vec2::new(32.0, 32.0)));
        menu_response.on_hover_text("Menu");
    }

    fn render_bookmarks_bar(&self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.label("Bookmarks Bar - Not implemented yet");
        });
    }

    fn render_status_bar(&self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            // Zoom indicator
            if let Some(tab) = self.browser.active_tab() {
                let zoom = tab.zoom();
                let zoom_text = format!("{:.0}%", zoom * 100.0);
                ui.label(RichText::new(zoom_text).size(11.0).color(ui.visuals().weak_text_color()));
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                // Status text (hovered link, loading status, etc.)
                ui.label(RichText::new("Ready").size(11.0).color(ui.visuals().weak_text_color()));
            });
        });
    }
}

/// Handle keyboard shortcuts
pub fn handle_shortcuts(ctx: &Context, browser: &Arc<Browser>) {
    let input = ctx.input(|i| i.clone());

    // Ctrl+T - New tab
    if input.modifiers.ctrl && input.key_pressed(egui::Key::T) {
        browser.new_tab_active(None, false);
    }

    // Ctrl+W - Close tab
    if input.modifiers.ctrl && input.key_pressed(egui::Key::W) {
        if let Some(tab_id) = browser.active_tab_id() {
            browser.close_tab(tab_id);
        }
    }

    // Ctrl+Shift+T - Reopen closed tab (would need history)
    if input.modifiers.ctrl && input.modifiers.shift && input.key_pressed(egui::Key::T) {
        // TODO: Implement
    }

    // Ctrl+L - Focus address bar
    if input.modifiers.ctrl && input.key_pressed(egui::Key::L) {
        // Handled by address bar focus logic
    }

    // Ctrl+Tab / Ctrl+Shift+Tab - Switch tabs
    if input.modifiers.ctrl && input.key_pressed(egui::Key::Tab) {
        let tabs = browser.all_tabs();
        if tabs.len() > 1 {
            let active = browser.active_tab_id();
            let current_idx = tabs.iter().position(|t| Some(t.id()) == active).unwrap_or(0);
            let next_idx = if input.modifiers.shift {
                (current_idx + tabs.len() - 1) % tabs.len()
            } else {
                (current_idx + 1) % tabs.len()
            };
            browser.set_active_tab(Some(tabs[next_idx].id()));
        }
    }

    // F11 - Toggle fullscreen
    if input.key_pressed(egui::Key::F11) {
        // Would need window access
    }

    // Ctrl++ / Ctrl+- / Ctrl+0 - Zoom
    if input.modifiers.ctrl && input.key_pressed(egui::Key::Plus) {
        if let Some(tab) = browser.active_tab() {
            tab.set_zoom(tab.zoom() + 0.1);
        }
    }

    if input.modifiers.ctrl && input.key_pressed(egui::Key::Minus) {
        if let Some(tab) = browser.active_tab() {
            tab.set_zoom(tab.zoom() - 0.1);
        }
    }

    if input.modifiers.ctrl && input.key_pressed(egui::Key::Num0) {
        if let Some(tab) = browser.active_tab() {
            tab.set_zoom(1.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use skua_core::Browser;

    #[test]
    fn test_chrome_creation() {
        let browser = Arc::new(Browser::builder().build().unwrap());
        let theme = Arc::new(crate::Theme::new());
        let chrome = Chrome::new(browser, theme);
        assert!(!chrome.address_bar_focused);
    }
}