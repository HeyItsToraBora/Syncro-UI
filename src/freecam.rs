//! Free Cam section: detached spectator camera settings.
//! UI state only; the game side reads `FreeCamSettings` later.

use eframe::egui::{self, CornerRadius, Key, RichText, Sense, Stroke, vec2};

use serde::{Deserialize, Serialize};

use crate::esp::{card, collapsible_card, dim_unless, switch};
use crate::theme;

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct FreeCamSettings {
    /// Master switch for the free camera.
    pub enabled: bool,
    /// Key that toggles the free camera in game.
    pub toggle_key: Key,

    // Movement
    /// Base speed in metres per second.
    pub speed: f32,
    /// Speed multiplier while holding Shift.
    pub fast_multiplier: f32,
    /// Speed multiplier while holding Ctrl.
    pub slow_multiplier: f32,
    /// 0 = instant, 1 = very smooth.
    pub smoothing: f32,
    /// Collide with walls and the ground instead of flying through them.
    pub collision: bool,

    // Camera
    pub sensitivity: f32,
    /// Field of view in degrees.
    pub fov: f32,
    pub invert_y: bool,

    // Display
    pub hide_hud: bool,
    pub show_crosshair: bool,
    /// Show the camera's position and speed on screen.
    pub show_info: bool,

    /// UI-only: waiting for a key press to rebind `toggle_key`.
    #[serde(skip)]
    listening: bool,
}

impl Default for FreeCamSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            toggle_key: Key::F6,
            speed: 10.0,
            fast_multiplier: 3.0,
            slow_multiplier: 0.25,
            smoothing: 0.3,
            collision: false,
            sensitivity: 1.0,
            fov: 90.0,
            invert_y: false,
            hide_hud: true,
            show_crosshair: false,
            show_info: true,
            listening: false,
        }
    }
}

pub fn show(ui: &mut egui::Ui, s: &mut FreeCamSettings) {
    master_card(ui, s);
    ui.add_space(12.0);

    let enabled = s.enabled;
    ui.add_enabled_ui(enabled, |ui| {
        dim_unless(ui, enabled);
        if ui.available_width() >= 620.0 {
            ui.columns(2, |cols| {
                movement_card(&mut cols[0], s);
                camera_card(&mut cols[1], s);
                cols[1].add_space(12.0);
                display_card(&mut cols[1], s);
            });
        } else {
            movement_card(ui, s);
            ui.add_space(12.0);
            camera_card(ui, s);
            ui.add_space(12.0);
            display_card(ui, s);
        }
    });
    ui.add_space(12.0);
}

fn master_card(ui: &mut egui::Ui, s: &mut FreeCamSettings) {
    card(ui, |ui| {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.label(RichText::new("Free Cam").size(17.0).strong());
                let (text, color) = if s.enabled {
                    (
                        format!("Enabled · press {} in game to toggle", s.toggle_key.name()),
                        theme::SUCCESS,
                    )
                } else {
                    ("Disabled".to_owned(), theme::TEXT_MUTED)
                };
                ui.label(RichText::new(text).small().color(color));
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                switch(ui, &mut s.enabled);
            });
        });

        ui.add_space(12.0);
        ui.separator();
        ui.add_space(8.0);

        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.label("Toggle key");
                ui.label(
                    RichText::new("Click, then press a key · Esc to cancel")
                        .small()
                        .color(theme::TEXT_MUTED),
                );
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                key_binder(ui, &mut s.toggle_key, &mut s.listening);
            });
        });

        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("Controls:").small().color(theme::TEXT_MUTED));
            for (keys, what) in [
                ("W A S D", "move"),
                ("Space / C", "up / down"),
                ("Shift", "fast"),
                ("Ctrl", "slow"),
                ("Mouse", "look"),
            ] {
                key_chip(ui, keys);
                ui.label(RichText::new(what).small().color(theme::TEXT_MUTED));
                ui.add_space(6.0);
            }
        });
    });
}

fn movement_card(ui: &mut egui::Ui, s: &mut FreeCamSettings) {
    collapsible_card(
        ui,
        s,
        "freecam_card_movement",
        "Movement",
        "Speed and feel".to_owned(),
        0.0,
        |_, _| {},
        |ui, s| {
            setting_slider(ui, "Speed", &mut s.speed, 1.0..=100.0, 1.0, |v| {
                format!("{v:.0} m/s")
            });
            setting_slider(
                ui,
                "Fast multiplier (Shift)",
                &mut s.fast_multiplier,
                1.0..=10.0,
                0.5,
                |v| format!("×{v:.1}"),
            );
            setting_slider(
                ui,
                "Slow multiplier (Ctrl)",
                &mut s.slow_multiplier,
                0.05..=1.0,
                0.05,
                |v| format!("×{v:.2}"),
            );
            setting_slider(ui, "Smoothing", &mut s.smoothing, 0.0..=1.0, 0.05, |v| {
                if v == 0.0 {
                    "Off".to_owned()
                } else {
                    format!("{:.0}%", v * 100.0)
                }
            });
            ui.add_space(4.0);
            setting_switch(
                ui,
                "Collision",
                "Stop at walls and the ground instead of flying through",
                &mut s.collision,
            );
        },
    );
}

fn camera_card(ui: &mut egui::Ui, s: &mut FreeCamSettings) {
    collapsible_card(
        ui,
        s,
        "freecam_card_camera",
        "Camera",
        "Look and field of view".to_owned(),
        0.0,
        |_, _| {},
        |ui, s| {
            setting_slider(
                ui,
                "Mouse sensitivity",
                &mut s.sensitivity,
                0.1..=5.0,
                0.1,
                |v| format!("{v:.1}"),
            );
            setting_slider(ui, "Field of view", &mut s.fov, 60.0..=120.0, 1.0, |v| {
                format!("{v:.0}°")
            });
            ui.add_space(4.0);
            setting_switch(
                ui,
                "Invert Y",
                "Moving the mouse up looks down",
                &mut s.invert_y,
            );
        },
    );
}

fn display_card(ui: &mut egui::Ui, s: &mut FreeCamSettings) {
    collapsible_card(
        ui,
        s,
        "freecam_card_display",
        "Display",
        "What's on screen while flying".to_owned(),
        0.0,
        |_, _| {},
        |ui, s| {
            setting_switch(
                ui,
                "Hide HUD",
                "Clean view for screenshots",
                &mut s.hide_hud,
            );
            setting_switch(
                ui,
                "Crosshair",
                "Dot in the middle of the screen",
                &mut s.show_crosshair,
            );
            setting_switch(
                ui,
                "Camera info",
                "Show position and speed in the corner",
                &mut s.show_info,
            );
        },
    );
}

/// Label + value on one line, full-width slider below.
fn setting_slider(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    step: f64,
    fmt: impl Fn(f32) -> String,
) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).color(theme::TEXT_MUTED));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(RichText::new(fmt(*value)).strong());
        });
    });
    ui.spacing_mut().slider_width = ui.available_width();
    ui.add(
        egui::Slider::new(value, range)
            .step_by(step)
            .trailing_fill(true)
            .show_value(false),
    );
    ui.add_space(10.0);
}

/// Label + description on the left, switch on the right.
fn setting_switch(ui: &mut egui::Ui, label: &str, description: &str, on: &mut bool) {
    ui.horizontal(|ui| {
        // Leave room for the switch so long descriptions wrap instead of overlapping it.
        let text_w = (ui.available_width() - 60.0).max(80.0);
        ui.vertical(|ui| {
            ui.set_max_width(text_w);
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.label(label);
            ui.add(
                egui::Label::new(RichText::new(description).small().color(theme::TEXT_MUTED))
                    .wrap(),
            );
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            switch(ui, on);
        });
    });
    ui.add_space(8.0);
}

/// Button showing the bound key. Click it, then press a key to rebind.
fn key_binder(ui: &mut egui::Ui, key: &mut Key, listening: &mut bool) {
    if *listening {
        let pressed = ui.input(|i| {
            i.events.iter().find_map(|e| match e {
                egui::Event::Key {
                    key, pressed: true, ..
                } => Some(*key),
                _ => None,
            })
        });
        match pressed {
            Some(Key::Escape) => *listening = false,
            Some(k) => {
                *key = k;
                *listening = false;
            }
            None => {}
        }
    }

    let text = if *listening {
        "Press a key…".to_owned()
    } else {
        key.name().to_owned()
    };
    let btn = egui::Button::new(RichText::new(text).strong())
        .fill(if *listening {
            theme::ACCENT_SOFT
        } else {
            theme::INPUT
        })
        .stroke(Stroke::new(
            1.0_f32,
            if *listening {
                theme::ACCENT
            } else {
                theme::INPUT_BORDER
            },
        ))
        .min_size(vec2(110.0, 34.0));
    if ui.add(btn).clicked() {
        *listening = !*listening;
    }
}

/// Small keycap-style label.
fn key_chip(ui: &mut egui::Ui, text: &str) {
    let galley = ui.painter().layout_no_wrap(
        text.to_owned(),
        egui::FontId::proportional(12.0),
        theme::TEXT,
    );
    let size = galley.size() + vec2(12.0, 6.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(4), theme::INPUT);
    p.rect_stroke(
        rect,
        CornerRadius::same(4),
        Stroke::new(1.0_f32, theme::INPUT_BORDER),
        egui::StrokeKind::Inside,
    );
    p.galley(rect.min + vec2(6.0, 3.0), galley, theme::TEXT);
}
