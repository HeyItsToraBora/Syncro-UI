//! ESP section: master switch, which players/loot to show, what to draw,
//! max distances and per-option colors.
//! UI state only; the game/overlay side reads `EspSettings` later.

use eframe::egui::{
    self, Color32, CornerRadius, Frame, Margin, RichText, Sense, Stroke, color_picker, vec2,
};

use serde::{Deserialize, Serialize};

use crate::theme;

/// An on/off option with a color (used for the swatch and later for the overlay).
#[derive(Clone, Serialize, Deserialize)]
pub struct Toggle {
    /// Fixed in code; restored from defaults on load.
    #[serde(skip)]
    pub label: &'static str,
    /// Saved copy of the label. If it no longer matches the code (an option was
    /// renamed or reordered), the saved values are dropped for the new defaults.
    #[serde(rename = "label", default)]
    key: String,
    pub color: Color32,
    pub enabled: bool,
}

impl Toggle {
    fn new(label: &'static str, color: Color32) -> Self {
        Self {
            label,
            key: label.to_owned(),
            color,
            enabled: false,
        }
    }
}

/// A group of car models sharing a rarity tier and color (e.g. Common, Exotic).
#[derive(Serialize, Deserialize)]
pub struct CarTier {
    #[serde(skip)]
    pub name: &'static str,
    pub color: Color32,
    pub cars: Vec<Toggle>,
}

impl CarTier {
    fn new(name: &'static str, color: Color32, cars: &[&'static str]) -> Self {
        Self {
            name,
            color,
            cars: cars.iter().map(|&c| Toggle::new(c, color)).collect(),
        }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct EspSettings {
    /// Master switch: when off, nothing is drawn regardless of the options below.
    pub enabled: bool,
    /// Switch for player ESP.
    pub players_enabled: bool,
    pub players: [Toggle; 4],
    /// What to draw on each visible player.
    pub draw: [Toggle; 5],
    pub player_max_distance: f32,
    /// Switch for loot ESP.
    pub loot_enabled: bool,
    /// Loot rarities to show.
    pub loot: [Toggle; 5],
    /// Loot kinds to show (boxes, cash, ...).
    pub loot_types: [Toggle; 4],
    pub loot_max_distance: f32,
    /// Switch for world-object ESP.
    pub world_enabled: bool,
    /// World objects to show (houses, safes, ...).
    pub world: [Toggle; 7],
    pub world_max_distance: f32,
    /// Switch for vehicle ESP.
    pub vehicles_enabled: bool,
    /// Car models to show, grouped by rarity tier.
    pub car_tiers: Vec<CarTier>,
    /// What to draw on each visible vehicle.
    pub vehicle_draw: [Toggle; 4],
    pub vehicle_max_distance: f32,
}

/// Width reserved in ESP card headers for Select all + switch.
const CARD_CONTROLS_WIDTH: f32 = 141.0;

pub const DISTANCE_RANGE: std::ops::RangeInclusive<f32> = 25.0..=1000.0;

impl Default for EspSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            players_enabled: true,
            players: [
                Toggle::new("Police", Color32::from_rgb(0x3B, 0x82, 0xF6)),
                Toggle::new("Robbers", Color32::from_rgb(0xEF, 0x44, 0x44)),
                Toggle::new("Civilians", Color32::from_rgb(0xD1, 0xD5, 0xDB)),
                Toggle::new("Team", Color32::from_rgb(0x22, 0xC5, 0x5E)),
            ],
            draw: [
                Toggle::new("Names", Color32::from_rgb(0xF3, 0xF4, 0xF6)),
                Toggle::new("Skeleton", Color32::from_rgb(0xA5, 0xB4, 0xFC)),
                Toggle::new("Weapon", Color32::from_rgb(0xFB, 0xBF, 0x24)),
                Toggle::new("Armor type", Color32::from_rgb(0x2D, 0xD4, 0xBF)),
                Toggle::new("Distance", Color32::from_rgb(0x94, 0xA3, 0xB8)),
            ],
            player_max_distance: 300.0,
            // Ordered from lowest to highest rarity.
            loot_enabled: true,
            loot: [
                Toggle::new("Common", Color32::from_rgb(0x9C, 0xA3, 0xAF)),
                Toggle::new("Uncommon", Color32::from_rgb(0x4A, 0xDE, 0x80)),
                Toggle::new("Epic", Color32::from_rgb(0xF4, 0x72, 0xB6)),
                Toggle::new("Legendary", Color32::from_rgb(0xF5, 0x9E, 0x0B)),
                Toggle::new("Exotic", Color32::from_rgb(0xEF, 0x44, 0x44)),
            ],
            loot_types: [
                Toggle::new("Loot boxes", Color32::from_rgb(0xC0, 0x84, 0xFC)),
                Toggle::new("Cash", Color32::from_rgb(0x4A, 0xDE, 0x80)),
                Toggle::new("Bags", Color32::from_rgb(0xFB, 0x92, 0x3C)),
                Toggle::new("Cargo", Color32::from_rgb(0xFA, 0xCC, 0x15)),
            ],
            loot_max_distance: 150.0,
            world_enabled: true,
            world: [
                Toggle::new("Houses", Color32::from_rgb(0x93, 0xC5, 0xFD)),
                Toggle::new("House owner", Color32::from_rgb(0xF3, 0xF4, 0xF6)),
                Toggle::new("Safes", Color32::from_rgb(0xFB, 0xBF, 0x24)),
                Toggle::new("Storage boxes", Color32::from_rgb(0xC0, 0x84, 0xFC)),
                Toggle::new("Workbenches", Color32::from_rgb(0xFB, 0x92, 0x3C)),
                Toggle::new("Doors", Color32::from_rgb(0x94, 0xA3, 0xB8)),
                Toggle::new("Cash tables", Color32::from_rgb(0x4A, 0xDE, 0x80)),
            ],
            world_max_distance: 200.0,
            vehicles_enabled: true,
            car_tiers: vec![
                CarTier::new(
                    "Common",
                    Color32::from_rgb(0x22, 0xC5, 0x5E),
                    &["Fukurou Tensa", "Longhorn Van"],
                ),
                CarTier::new(
                    "Epic",
                    Color32::from_rgb(0xF4, 0x72, 0xB6),
                    &["Longhorn Titan", "Royal E"],
                ),
                CarTier::new(
                    "Legendary",
                    Color32::from_rgb(0xEA, 0xB3, 0x08),
                    &["Royal J", "Longhorn Wild"],
                ),
                CarTier::new(
                    "Exotic",
                    Color32::from_rgb(0xEF, 0x44, 0x44),
                    &["Buletti Soltempra", "Romanov R8"],
                ),
            ],
            vehicle_draw: [
                Toggle::new("Name", Color32::from_rgb(0xF3, 0xF4, 0xF6)),
                Toggle::new("Driver", Color32::from_rgb(0xFB, 0xBF, 0x24)),
                Toggle::new("Health", Color32::from_rgb(0xF8, 0x71, 0x71)),
                Toggle::new("Distance", Color32::from_rgb(0x94, 0xA3, 0xB8)),
            ],
            vehicle_max_distance: 500.0,
        }
    }
}

impl EspSettings {
    /// After loading from disk: put back the labels. An option whose saved name
    /// doesn't match the code anymore gets its defaults; if a list's length
    /// changed, that whole list is reset.
    pub fn restore_labels(&mut self) {
        let d = Self::default();
        copy_labels(&mut self.players, &d.players);
        copy_labels(&mut self.draw, &d.draw);
        copy_labels(&mut self.loot, &d.loot);
        copy_labels(&mut self.loot_types, &d.loot_types);
        copy_labels(&mut self.world, &d.world);
        copy_labels(&mut self.vehicle_draw, &d.vehicle_draw);

        let tiers_match = self.car_tiers.len() == d.car_tiers.len()
            && self
                .car_tiers
                .iter()
                .zip(&d.car_tiers)
                .all(|(a, b)| a.cars.len() == b.cars.len());
        if tiers_match {
            for (t, dt) in self.car_tiers.iter_mut().zip(&d.car_tiers) {
                t.name = dt.name;
                copy_labels(&mut t.cars, &dt.cars);
            }
        } else {
            self.car_tiers = d.car_tiers;
        }
    }
}

fn copy_labels(dst: &mut [Toggle], src: &[Toggle]) {
    for (a, b) in dst.iter_mut().zip(src) {
        if a.key == b.key {
            a.label = b.label;
        } else {
            *a = b.clone();
        }
    }
}

pub fn show(ui: &mut egui::Ui, s: &mut EspSettings) {
    master_switch(ui, &mut s.enabled);
    ui.add_space(12.0);

    // Everything below is greyed out and locked while ESP is off.
    let enabled = s.enabled;
    ui.add_enabled_ui(enabled, |ui| {
        if !enabled {
            ui.multiply_opacity(0.4);
        }

        if ui.available_width() >= 620.0 {
            ui.columns(2, |cols| {
                players_card(&mut cols[0], s);
                cols[0].add_space(12.0);
                vehicles_card(&mut cols[0], s);
                loot_card(&mut cols[1], s);
                cols[1].add_space(12.0);
                world_card(&mut cols[1], s);
            });
        } else {
            players_card(ui, s);
            ui.add_space(12.0);
            vehicles_card(ui, s);
            ui.add_space(12.0);
            loot_card(ui, s);
            ui.add_space(12.0);
            world_card(ui, s);
        }
    });
    ui.add_space(12.0);
}

/// Collapsible group of toggles inside a card (e.g. "Draw", "Types").
fn dropdown(ui: &mut egui::Ui, id: &str, title: &str, subtitle: &str, items: &mut [Toggle]) {
    let summary = summarize(items);
    dropdown_shell(ui, id, title, summary, |ui| {
        ui.horizontal(|ui| {
            ui.add_space(10.0);
            ui.label(RichText::new(subtitle).small().color(theme::TEXT_MUTED));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                select_all_link(ui, items);
            });
        });
        ui.add_space(4.0);
        rows(ui, items);
    });
}

/// "Nothing", "All", or the enabled labels joined by commas.
fn summarize(items: &[Toggle]) -> String {
    let on: Vec<&str> = items
        .iter()
        .filter(|t| t.enabled)
        .map(|t| t.label)
        .collect();
    match on.len() {
        0 => "Nothing".to_owned(),
        n if n == items.len() => "All".to_owned(),
        _ => on.join(", "),
    }
}

/// Clickable header row (title, summary, chevron) with a collapsible body.
fn dropdown_shell(
    ui: &mut egui::Ui,
    id: &str,
    title: &str,
    summary: String,
    body: impl FnOnce(&mut egui::Ui),
) {
    let id = ui.make_persistent_id(id);
    let mut state =
        egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id, false);

    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    if resp.clicked() {
        state.toggle(ui);
    }
    let openness = state.openness(ui.ctx());

    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        if resp.hovered() {
            p.rect_filled(
                rect,
                CornerRadius::same(theme::RADIUS),
                Color32::from_white_alpha(6),
            );
        }
        p.text(
            rect.left_center() + vec2(10.0, 0.0),
            egui::Align2::LEFT_CENTER,
            title,
            egui::FontId::proportional(15.0),
            theme::TEXT,
        );

        let chevron_c = rect.right_center() - vec2(20.0, 0.0);
        // Right-aligned, single line, truncated with "…" if too long.
        let mut job = egui::text::LayoutJob::simple_singleline(
            summary,
            egui::FontId::proportional(12.5),
            theme::TEXT_MUTED,
        );
        job.wrap = egui::text::TextWrapping::truncate_at_width(rect.width() - 110.0);
        let galley = ui.fonts_mut(|f| f.layout_job(job));
        let pos = egui::pos2(
            chevron_c.x - 14.0 - galley.size().x,
            rect.center().y - galley.size().y / 2.0,
        );
        p.galley(pos, galley, theme::TEXT_MUTED);

        // Chevron: points right when closed, down when open.
        let angle = egui::lerp(0.0..=std::f32::consts::FRAC_PI_2, openness);
        let rot = egui::emath::Rot2::from_angle(angle);
        let pts = [vec2(-3.0, -5.0), vec2(3.0, 0.0), vec2(-3.0, 5.0)].map(|v| chevron_c + rot * v);
        p.line(pts.to_vec(), Stroke::new(1.8_f32, theme::TEXT_MUTED));
    }

    state.show_body_unindented(ui, body);
}

/// Cars grouped by tier: a colored tier heading with its own Select all, then the cars.
fn car_tiers(ui: &mut egui::Ui, tiers: &mut [CarTier]) {
    for tier in tiers.iter_mut() {
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.add_space(10.0);
            let (r, _) = ui.allocate_exact_size(vec2(8.0, 8.0), Sense::hover());
            ui.painter().circle_filled(r.center(), 4.0, tier.color);
            ui.label(
                RichText::new(tier.name.to_uppercase())
                    .small()
                    .strong()
                    .color(theme::TEXT_MUTED),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                select_all_link(ui, &mut tier.cars);
            });
        });
        rows(ui, &mut tier.cars);
    }
}

fn players_card(ui: &mut egui::Ui, s: &mut EspSettings) {
    let subtitle = if s.players_enabled {
        format!("Player types · {}", summarize(&s.players))
    } else {
        "Off".to_owned()
    };
    collapsible_card(
        ui,
        s,
        "esp_card_players",
        "Players",
        subtitle,
        CARD_CONTROLS_WIDTH,
        |ui, s| {
            switch(ui, &mut s.players_enabled);
            ui.add_space(12.0);
            ui.add_enabled_ui(s.players_enabled, |ui| select_all_link(ui, &mut s.players));
        },
        |ui, s| {
            dim_unless(ui, s.players_enabled);
            rows(ui, &mut s.players);
            ui.add_space(12.0);
            ui.separator();
            ui.add_space(4.0);
            dropdown(
                ui,
                "esp_player_draw",
                "Draw",
                "What to show on each player",
                &mut s.draw,
            );
            distance_slider(ui, &mut s.player_max_distance);
        },
    );
}

fn loot_card(ui: &mut egui::Ui, s: &mut EspSettings) {
    let subtitle = if s.loot_enabled {
        format!("Rarities · {}", summarize(&s.loot))
    } else {
        "Off".to_owned()
    };
    collapsible_card(
        ui,
        s,
        "esp_card_loot",
        "Loot",
        subtitle,
        CARD_CONTROLS_WIDTH,
        |ui, s| {
            switch(ui, &mut s.loot_enabled);
            ui.add_space(12.0);
            ui.add_enabled_ui(s.loot_enabled, |ui| select_all_link(ui, &mut s.loot));
        },
        |ui, s| {
            dim_unless(ui, s.loot_enabled);
            rows(ui, &mut s.loot);
            ui.add_space(12.0);
            ui.separator();
            ui.add_space(4.0);
            dropdown(
                ui,
                "esp_loot_types",
                "Types",
                "Which kinds of loot to show",
                &mut s.loot_types,
            );
            distance_slider(ui, &mut s.loot_max_distance);
        },
    );
}

fn world_card(ui: &mut egui::Ui, s: &mut EspSettings) {
    let subtitle = if s.world_enabled {
        format!("Objects · {}", summarize(&s.world))
    } else {
        "Off".to_owned()
    };
    collapsible_card(
        ui,
        s,
        "esp_card_world",
        "World",
        subtitle,
        CARD_CONTROLS_WIDTH,
        |ui, s| {
            switch(ui, &mut s.world_enabled);
            ui.add_space(12.0);
            ui.add_enabled_ui(s.world_enabled, |ui| select_all_link(ui, &mut s.world));
        },
        |ui, s| {
            dim_unless(ui, s.world_enabled);
            rows(ui, &mut s.world);
            distance_slider(ui, &mut s.world_max_distance);
        },
    );
}

fn vehicles_card(ui: &mut egui::Ui, s: &mut EspSettings) {
    let total: usize = s.car_tiers.iter().map(|t| t.cars.len()).sum();
    let on_count = s
        .car_tiers
        .iter()
        .flat_map(|t| t.cars.iter())
        .filter(|c| c.enabled)
        .count();
    let subtitle = if s.vehicles_enabled {
        format!("Cars · {on_count} of {total}")
    } else {
        "Off".to_owned()
    };

    collapsible_card(
        ui,
        s,
        "esp_card_vehicles",
        "Vehicles",
        subtitle,
        CARD_CONTROLS_WIDTH,
        |ui, s| {
            switch(ui, &mut s.vehicles_enabled);
            ui.add_space(12.0);
            ui.add_enabled_ui(s.vehicles_enabled, |ui| {
                let all_on = on_count == total;
                let text = if all_on { "Clear" } else { "Select all" };
                if ui
                    .link(RichText::new(text).small().color(theme::ACCENT_HOVER))
                    .clicked()
                {
                    for c in s.car_tiers.iter_mut().flat_map(|t| t.cars.iter_mut()) {
                        c.enabled = !all_on;
                    }
                }
            });
        },
        |ui, s| {
            dim_unless(ui, s.vehicles_enabled);
            car_tiers(ui, &mut s.car_tiers);
            ui.add_space(12.0);
            ui.separator();
            ui.add_space(4.0);
            dropdown(
                ui,
                "esp_vehicle_draw",
                "Draw",
                "What to show on each vehicle",
                &mut s.vehicle_draw,
            );
            distance_slider(ui, &mut s.vehicle_max_distance);
        },
    );
}

/// A card whose body can be minimized. Click the title or the chevron to toggle.
/// `controls` are laid out right-to-left next to the chevron and stay visible when minimized.
pub(crate) fn collapsible_card<T>(
    ui: &mut egui::Ui,
    data: &mut T,
    id: &str,
    title: &str,
    subtitle: String,
    controls_width: f32,
    controls: impl FnOnce(&mut egui::Ui, &mut T),
    body: impl FnOnce(&mut egui::Ui, &mut T),
) {
    card(ui, |ui| {
        let id = ui.make_persistent_id(id);
        let mut state =
            egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id, true);

        let mut toggle = false;
        ui.horizontal(|ui| {
            // Leave room on the right for the controls and the chevron.
            let title_w = (ui.available_width() - controls_width - 34.0).max(80.0);
            let title_resp = ui
                .vertical(|ui| {
                    ui.set_max_width(title_w);
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.label(RichText::new(title).size(17.0).strong());
                    ui.add(
                        egui::Label::new(RichText::new(subtitle).small().color(theme::TEXT_MUTED))
                            .truncate(),
                    );
                })
                .response;
            let title_resp = ui
                .interact(title_resp.rect, id.with("title"), Sense::click())
                .on_hover_cursor(egui::CursorIcon::PointingHand);
            toggle |= title_resp.clicked();

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                toggle |= chevron_button(ui, state.openness(ui.ctx())).clicked();
                ui.add_space(6.0);
                controls(ui, data);
            });
        });
        if toggle {
            state.toggle(ui);
        }

        state.show_body_unindented(ui, |ui| {
            ui.add_space(10.0);
            body(ui, data);
        });
    });
}

/// Small square button with a chevron: right when minimized, down when open.
fn chevron_button(ui: &mut egui::Ui, openness: f32) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(28.0, 28.0), Sense::click());
    let resp = resp
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(if openness > 0.5 { "Minimize" } else { "Expand" });
    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        if resp.hovered() {
            p.rect_filled(rect, CornerRadius::same(6), Color32::from_white_alpha(10));
        }
        let c = rect.center();
        let angle = egui::lerp(0.0..=std::f32::consts::FRAC_PI_2, openness);
        let rot = egui::emath::Rot2::from_angle(angle);
        let pts = [vec2(-3.0, -5.0), vec2(3.0, 0.0), vec2(-3.0, 5.0)].map(|v| c + rot * v);
        let color = if resp.hovered() {
            theme::TEXT
        } else {
            theme::TEXT_MUTED
        };
        p.line(pts.to_vec(), Stroke::new(1.8_f32, color));
    }
    resp
}

/// Grey out and lock the rest of this UI when a section's switch is off.
pub(crate) fn dim_unless(ui: &mut egui::Ui, on: bool) {
    if !on {
        ui.disable();
        ui.multiply_opacity(0.4);
    }
}

pub(crate) fn card(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    Frame::new()
        .fill(theme::CARD)
        .stroke(Stroke::new(1.0_f32, theme::CARD_BORDER))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::same(20))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui);
        });
}

fn master_switch(ui: &mut egui::Ui, on: &mut bool) {
    card(ui, |ui| {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.label(RichText::new("ESP").size(17.0).strong());
                let (text, color) = if *on {
                    ("Overlay is on", theme::SUCCESS)
                } else {
                    ("Overlay is off — nothing will be drawn", theme::TEXT_MUTED)
                };
                ui.label(RichText::new(text).small().color(color));
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                switch(ui, on);
            });
        });
    });
}

/// Pill-shaped on/off switch.
pub(crate) fn switch(ui: &mut egui::Ui, on: &mut bool) -> egui::Response {
    let (rect, mut resp) = ui.allocate_exact_size(vec2(46.0, 26.0), Sense::click());
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);

    if ui.is_rect_visible(rect) {
        let t = ui.ctx().animate_bool_responsive(resp.id, *on);
        let radius = rect.height() / 2.0;
        let bg = lerp_color(theme::INPUT_BORDER, theme::ACCENT, t);
        ui.painter().rect_filled(rect, radius, bg);
        let x = egui::lerp(rect.left() + radius..=rect.right() - radius, t);
        ui.painter()
            .circle_filled(egui::pos2(x, rect.center().y), radius - 3.0, Color32::WHITE);
    }
    resp
}

fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b()))
}

fn select_all_link(ui: &mut egui::Ui, items: &mut [Toggle]) {
    let all_on = items.iter().all(|t| t.enabled);
    let text = if all_on { "Clear" } else { "Select all" };
    if ui
        .link(RichText::new(text).small().color(theme::ACCENT_HOVER))
        .clicked()
    {
        items.iter_mut().for_each(|t| t.enabled = !all_on);
    }
}

fn rows(ui: &mut egui::Ui, items: &mut [Toggle]) {
    for item in items.iter_mut() {
        toggle_row(ui, item);
    }
}

fn distance_slider(ui: &mut egui::Ui, value: &mut f32) {
    ui.add_space(8.0);
    ui.separator();
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        ui.label(RichText::new("Max distance").color(theme::TEXT_MUTED));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(RichText::new(format!("{value:.0} m")).strong());
        });
    });
    ui.spacing_mut().slider_width = ui.available_width();
    ui.add(
        egui::Slider::new(value, DISTANCE_RANGE)
            .step_by(5.0)
            .trailing_fill(true)
            .show_value(false),
    );
}

/// Full-width clickable row: color swatch (click to change), label, checkbox.
fn toggle_row(ui: &mut egui::Ui, t: &mut Toggle) {
    // Reserve a paint slot for the row background so it ends up behind the swatch.
    let bg_slot = ui.painter().add(egui::Shape::Noop);

    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::click());

    // The swatch is its own widget, added after the row so it gets the click.
    // A child UI doesn't move the parent's cursor.
    let swatch =
        egui::Rect::from_center_size(rect.left_center() + vec2(18.0, 0.0), vec2(16.0, 16.0));
    let mut swatch_ui = ui.new_child(egui::UiBuilder::new().max_rect(swatch));
    swatch_ui.spacing_mut().interact_size = swatch.size();
    color_picker::color_edit_button_srgba(
        &mut swatch_ui,
        &mut t.color,
        color_picker::Alpha::Opaque,
    )
    .on_hover_text("Change color");

    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    if resp.clicked() {
        t.enabled = !t.enabled;
    }

    if !ui.is_rect_visible(rect) {
        return;
    }
    let p = ui.painter();
    let r = CornerRadius::same(theme::RADIUS);

    let bg = if t.enabled {
        t.color.gamma_multiply(0.10)
    } else if resp.hovered() {
        Color32::from_white_alpha(6)
    } else {
        Color32::TRANSPARENT
    };
    p.set(bg_slot, egui::Shape::rect_filled(rect, r, bg));

    p.text(
        swatch.right_center() + vec2(12.0, 0.0),
        egui::Align2::LEFT_CENTER,
        t.label,
        egui::FontId::proportional(15.0),
        if t.enabled {
            theme::TEXT
        } else {
            theme::TEXT_MUTED
        },
    );

    // Checkbox
    let box_rect =
        egui::Rect::from_center_size(rect.right_center() - vec2(20.0, 0.0), vec2(18.0, 18.0));
    let box_r = CornerRadius::same(4);
    if t.enabled {
        p.rect_filled(box_rect, box_r, theme::ACCENT);
        let a = box_rect.left_center() + vec2(4.0, 0.0);
        let b = box_rect.center_bottom() + vec2(-1.5, -5.0);
        let c = box_rect.right_top() + vec2(-4.0, 5.0);
        p.line(vec![a, b, c], Stroke::new(2.0_f32, Color32::WHITE));
    } else {
        p.rect_filled(box_rect, box_r, theme::INPUT);
        let border = if resp.hovered() {
            theme::ACCENT.gamma_multiply(0.7)
        } else {
            theme::INPUT_BORDER
        };
        p.rect_stroke(
            box_rect,
            box_r,
            Stroke::new(1.0_f32, border),
            egui::StrokeKind::Inside,
        );
    }
}
