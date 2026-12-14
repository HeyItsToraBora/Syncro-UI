//! Main screen after sign-in: left sidebar navigation + content area.

use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, FontId, Frame, Layout, Margin, RichText, Sense,
    Stroke, vec2,
};

use serde::{Deserialize, Serialize};

use crate::assets::Assets;
use crate::config::Config;
use crate::settings::{self, Reset, SaveState, SettingsAction};
use crate::{esp, freecam, theme};

/// Seconds to wait after the last change before auto-saving.
const AUTO_SAVE_DELAY: f64 = 1.0;

const SIDEBAR_WIDTH: f32 = 230.0;

#[derive(Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Section {
    #[default]
    Esp,
    FreeCam,
    HawkEye,
    Settings,
}

impl Section {
    /// Pages listed under MENU. Settings is shown separately.
    pub const MENU: [Section; 3] = [Section::Esp, Section::FreeCam, Section::HawkEye];

    pub fn title(self) -> &'static str {
        match self {
            Section::Esp => "ESP",
            Section::FreeCam => "Free Cam",
            Section::HawkEye => "Hawk Eye",
            Section::Settings => "Settings",
        }
    }
}

pub enum HomeAction {
    SignOut,
}

pub struct HomeScreen {
    pub username: String,
    section: Section,
    pub config: Config,
    save: SaveState,
}

impl HomeScreen {
    /// Loads the saved config from disk.
    pub fn new(username: String) -> Self {
        let (config, error) = Config::load();
        let section = if config.remember_section {
            config.last_section
        } else {
            Section::default()
        };
        let mut save = SaveState::default();
        save.saved_json = config.to_json();
        save.error = error;
        Self {
            username,
            section,
            config,
            save,
        }
    }

    /// Write the config to disk now.
    pub fn save_now(&mut self) {
        let json = self.config.to_json();
        match Config::write(&json) {
            Ok(()) => {
                self.save.saved_json = json;
                self.save.dirty_since = None;
                self.save.error = None;
            }
            Err(e) => self.save.error = Some(format!("Couldn't save: {e}")),
        }
    }

    /// Save on exit / sign-out if auto-save is on and something changed.
    pub fn save_if_needed(&mut self) {
        if self.config.auto_save && self.save.dirty_since.is_some() {
            self.save_now();
        }
    }

    /// Track unsaved changes and auto-save once things settle.
    fn track_changes(&mut self, ctx: &egui::Context) {
        self.config.last_section = self.section;
        let changed = self.config.to_json() != self.save.saved_json;
        let now = ctx.input(|i| i.time);
        match (changed, self.save.dirty_since) {
            (false, _) => self.save.dirty_since = None,
            (true, None) => self.save.dirty_since = Some(now),
            (true, Some(_)) => {}
        }
        if let (true, Some(since)) = (self.config.auto_save, self.save.dirty_since) {
            let waited = now - since;
            if waited >= AUTO_SAVE_DELAY {
                self.save_now();
                ctx.request_repaint(); // refresh the "saved" status
            } else {
                ctx.request_repaint_after(std::time::Duration::from_secs_f64(
                    AUTO_SAVE_DELAY - waited,
                ));
            }
        }
    }

    fn handle_settings(&mut self, action: SettingsAction) {
        match action {
            SettingsAction::SaveNow => self.save_now(),
            SettingsAction::Reload => {
                let (config, error) = Config::load();
                self.save.saved_json = config.to_json();
                self.save.dirty_since = None;
                self.save.error = error;
                self.config = config;
                self.section = Section::Settings;
            }
            SettingsAction::Reset(Reset::Esp) => self.config.esp = Default::default(),
            SettingsAction::Reset(Reset::FreeCam) => self.config.freecam = Default::default(),
            SettingsAction::Reset(Reset::All) => self.config = Config::default(),
        }
    }

    pub fn show(&mut self, ctx: &egui::Context, assets: &Assets) -> Option<HomeAction> {
        let mut action = None;
        ctx.set_zoom_factor(self.config.ui_scale);

        egui::SidePanel::left("sidebar")
            .exact_width(SIDEBAR_WIDTH)
            .resizable(false)
            .frame(
                Frame::new()
                    .fill(theme::CARD)
                    .stroke(Stroke::new(1.0_f32, theme::CARD_BORDER))
                    .inner_margin(Margin::symmetric(14, 18)),
            )
            .show(ctx, |ui| {
                self.sidebar(ui, assets, &mut action);
            });

        egui::CentralPanel::default()
            .frame(Frame::new().fill(theme::BG).inner_margin(Margin::same(32)))
            .show(ctx, |ui| self.content(ui));

        self.track_changes(ctx);
        if matches!(action, Some(HomeAction::SignOut)) {
            self.save_if_needed();
        }
        action
    }

    fn sidebar(&mut self, ui: &mut egui::Ui, assets: &Assets, action: &mut Option<HomeAction>) {
        // Brand
        ui.horizontal(|ui| {
            ui.add(
                egui::Image::from_texture(egui::load::SizedTexture::from_handle(&assets.mark))
                    .fit_to_exact_size(vec2(30.0, 28.0)),
            );
            ui.label(RichText::new("Syncro Engine").size(17.0).strong());
        });

        ui.add_space(22.0);
        ui.label(RichText::new("MENU").small().color(theme::TEXT_MUTED));
        ui.add_space(2.0);

        for section in Section::MENU {
            if nav_item(ui, section.title(), self.section == section).clicked() {
                self.section = section;
            }
        }

        ui.add_space(18.0);
        ui.label(RichText::new("GENERAL").small().color(theme::TEXT_MUTED));
        ui.add_space(2.0);
        let label = if self.save.dirty_since.is_some() && !self.config.auto_save {
            "Settings  •" // unsaved changes
        } else {
            "Settings"
        };
        if nav_item(ui, label, self.section == Section::Settings).clicked() {
            self.section = Section::Settings;
        }

        // Account area pinned to the bottom.
        ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
            if ui
                .add_sized(
                    [ui.available_width(), 34.0],
                    egui::Button::new(RichText::new("Sign out").color(theme::TEXT_MUTED))
                        .fill(theme::INPUT),
                )
                .clicked()
            {
                *action = Some(HomeAction::SignOut);
            }
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                avatar(ui, &self.username);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    ui.label(RichText::new(&self.username).strong());
                    ui.label(RichText::new("Signed in").small().color(theme::TEXT_MUTED));
                });
            });
            ui.add_space(6.0);
            ui.separator();
        });
    }

    fn content(&mut self, ui: &mut egui::Ui) {
        ui.label(RichText::new(self.section.title()).size(28.0).strong());
        ui.add_space(16.0);

        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| match self.section {
                Section::Esp => esp::show(ui, &mut self.config.esp),
                Section::FreeCam => freecam::show(ui, &mut self.config.freecam),
                Section::HawkEye => placeholder(ui, self.section.title()),
                Section::Settings => {
                    if let Some(a) = settings::show(ui, &mut self.config, &mut self.save) {
                        self.handle_settings(a);
                    }
                }
            });
    }
}

fn placeholder(ui: &mut egui::Ui, title: &str) {
    Frame::new()
        .fill(theme::CARD)
        .stroke(Stroke::new(1.0_f32, theme::CARD_BORDER))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::same(24))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new("Nothing here yet").strong());
            ui.label(
                RichText::new(format!("Controls for {title} will appear here."))
                    .color(theme::TEXT_MUTED),
            );
        });
}

/// A full-width sidebar row with hover and selected states.
fn nav_item(ui: &mut egui::Ui, text: &str, selected: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);

    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let radius = CornerRadius::same(theme::RADIUS);

        if selected {
            painter.rect_filled(rect, radius, theme::ACCENT_SOFT);
            // Accent bar on the left edge.
            let bar = egui::Rect::from_min_size(
                rect.left_top() + vec2(0.0, 9.0),
                vec2(3.0, rect.height() - 18.0),
            );
            painter.rect_filled(bar, CornerRadius::same(2), theme::ACCENT);
        } else if resp.hovered() {
            painter.rect_filled(rect, radius, Color32::from_white_alpha(8));
        }

        let color = if selected || resp.hovered() {
            theme::TEXT
        } else {
            theme::TEXT_MUTED
        };
        painter.text(
            rect.left_center() + vec2(16.0, 0.0),
            Align2::LEFT_CENTER,
            text,
            FontId::proportional(15.0),
            color,
        );
    }
    resp
}

/// Round badge with the user's initial.
fn avatar(ui: &mut egui::Ui, name: &str) {
    let (rect, _) = ui.allocate_exact_size(vec2(34.0, 34.0), Sense::hover());
    let initial = name
        .chars()
        .next()
        .map(|c| c.to_uppercase().to_string())
        .unwrap_or_default();
    ui.painter()
        .circle_filled(rect.center(), 17.0, theme::ACCENT_SOFT);
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        initial,
        FontId::proportional(15.0),
        theme::ACCENT_HOVER,
    );
}
