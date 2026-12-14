//! Colors and global styling, taken from the Syncro logo.

use eframe::egui::{self, Color32, CornerRadius, FontFamily, FontId, Stroke, TextStyle};

pub const BG: Color32 = Color32::from_rgb(0x07, 0x0B, 0x14);
pub const CARD: Color32 = Color32::from_rgb(0x0F, 0x16, 0x24);
pub const CARD_BORDER: Color32 = Color32::from_rgb(0x1E, 0x29, 0x3B);
pub const INPUT: Color32 = Color32::from_rgb(0x0A, 0x10, 0x1C);
pub const INPUT_BORDER: Color32 = Color32::from_rgb(0x26, 0x33, 0x48);

pub const ACCENT: Color32 = Color32::from_rgb(0x00, 0x7B, 0xFA);
pub const ACCENT_HOVER: Color32 = Color32::from_rgb(0x2A, 0x93, 0xFF);
pub const ACCENT_SOFT: Color32 = Color32::from_rgb(0x0B, 0x24, 0x47);

pub const TEXT: Color32 = Color32::from_rgb(0xE6, 0xEA, 0xF0);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(0x8A, 0x96, 0xA8);
pub const ERROR: Color32 = Color32::from_rgb(0xF8, 0x71, 0x71);
pub const SUCCESS: Color32 = Color32::from_rgb(0x4A, 0xDE, 0x80);

pub const RADIUS: u8 = 8;

pub fn apply(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Dark);

    ctx.style_mut(|style| {
        style.text_styles = [
            (
                TextStyle::Heading,
                FontId::new(24.0, FontFamily::Proportional),
            ),
            (TextStyle::Body, FontId::new(15.0, FontFamily::Proportional)),
            (
                TextStyle::Button,
                FontId::new(15.0, FontFamily::Proportional),
            ),
            (
                TextStyle::Small,
                FontId::new(12.5, FontFamily::Proportional),
            ),
            (
                TextStyle::Monospace,
                FontId::new(14.0, FontFamily::Monospace),
            ),
        ]
        .into();

        style.spacing.item_spacing = egui::vec2(8.0, 8.0);
        style.spacing.button_padding = egui::vec2(14.0, 9.0);
        style.spacing.interact_size.y = 36.0;

        let v = &mut style.visuals;
        v.override_text_color = Some(TEXT);
        v.panel_fill = BG;
        v.window_fill = CARD;
        v.extreme_bg_color = INPUT; // text-edit background
        v.selection.bg_fill = ACCENT.gamma_multiply(0.45);
        v.selection.stroke = Stroke::new(1.0_f32, ACCENT_HOVER);
        v.hyperlink_color = ACCENT_HOVER;
        v.handle_shape = egui::style::HandleShape::Circle;
        v.text_cursor.stroke = Stroke::new(2.0_f32, ACCENT_HOVER);

        let r = CornerRadius::same(RADIUS);
        for w in [
            &mut v.widgets.noninteractive,
            &mut v.widgets.inactive,
            &mut v.widgets.hovered,
            &mut v.widgets.active,
            &mut v.widgets.open,
        ] {
            w.corner_radius = r;
        }
        v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, INPUT_BORDER);
        v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, ACCENT.gamma_multiply(0.7));
        v.widgets.active.bg_stroke = Stroke::new(1.5_f32, ACCENT);
    });
}
