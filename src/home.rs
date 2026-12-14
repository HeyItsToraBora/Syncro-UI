//! Main screen after sign-in: left sidebar navigation + content area.

use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, FontId, Frame, Layout, Margin, RichText, Sense,
    Stroke, vec2,
};

use crate::assets::Assets;
use crate::esp::{self, EspSettings};
use crate::freecam::{self, FreeCamSettings};
use crate::theme;

const SIDEBAR_WIDTH: f32 = 230.0;

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum Section {
    #[default]
    Esp,
    FreeCam,
    HawkEye,
}

impl Section {
    pub const ALL: [Section; 3] = [Section::Esp, Section::FreeCam, Section::HawkEye];

    pub fn title(self) -> &'static str {
        match self {
            Section::Esp => "ESP",
            Section::FreeCam => "Free Cam",
            Section::HawkEye => "Hawk Eye",
        }
    }
}

pub enum HomeAction {
    SignOut,
}

pub struct HomeScreen {
    pub username: String,
    section: Section,
    pub esp: EspSettings,
    pub freecam: FreeCamSettings,
}

impl HomeScreen {
    pub fn new(username: String) -> Self {
        Self {
            username,
            section: Section::default(),
            esp: EspSettings::default(),
            freecam: FreeCamSettings::default(),
        }
    }

    pub fn show(&mut self, ctx: &egui::Context, assets: &Assets) -> Option<HomeAction> {
        let mut action = None;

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

        for section in Section::ALL {
            if nav_item(ui, section.title(), self.section == section).clicked() {
                self.section = section;
            }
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
                Section::Esp => esp::show(ui, &mut self.esp),
                Section::FreeCam => freecam::show(ui, &mut self.freecam),
                Section::HawkEye => placeholder(ui, self.section.title()),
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
