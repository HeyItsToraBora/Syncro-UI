//! Settings page: saving/loading the config, resets, and interface options.

use eframe::egui::{self, CornerRadius, RichText, Stroke, vec2};

use crate::config::Config;
use crate::esp::{card, switch};
use crate::theme;

/// Save bookkeeping, owned by the home screen.
#[derive(Default)]
pub struct SaveState {
    /// JSON last written to (or read from) disk; compared to detect unsaved changes.
    pub saved_json: String,
    /// When the current unsaved changes started (egui time, seconds). Used to debounce auto-save.
    pub dirty_since: Option<f64>,
    /// Last load/save error, shown on the Settings page.
    pub error: Option<String>,
    /// Reset waiting for a second click to confirm.
    confirm: Option<Reset>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Reset {
    Esp,
    FreeCam,
    All,
}

pub enum SettingsAction {
    SaveNow,
    Reload,
    Reset(Reset),
}

pub fn show(ui: &mut egui::Ui, cfg: &mut Config, save: &mut SaveState) -> Option<SettingsAction> {
    let mut action = None;
    let unsaved = save.dirty_since.is_some();

    if ui.available_width() >= 620.0 {
        ui.columns(2, |cols| {
            config_card(&mut cols[0], cfg, save, unsaved, &mut action);
            interface_card(&mut cols[1], cfg);
            cols[1].add_space(12.0);
            reset_card(&mut cols[1], save, &mut action);
        });
    } else {
        config_card(ui, cfg, save, unsaved, &mut action);
        ui.add_space(12.0);
        interface_card(ui, cfg);
        ui.add_space(12.0);
        reset_card(ui, save, &mut action);
    }
    ui.add_space(4.0);
    about(ui);
    ui.add_space(12.0);
    action
}

fn title(ui: &mut egui::Ui, text: &str, sub: &str) {
    ui.label(RichText::new(text).size(17.0).strong());
    ui.label(RichText::new(sub).small().color(theme::TEXT_MUTED));
    ui.add_space(12.0);
}

fn config_card(
    ui: &mut egui::Ui,
    cfg: &mut Config,
    save: &SaveState,
    unsaved: bool,
    action: &mut Option<SettingsAction>,
) {
    card(ui, |ui| {
        title(ui, "Configuration", "Your ESP and Free Cam settings");

        // Status line
        let (dot, text) = if let Some(err) = &save.error {
            (theme::ERROR, err.clone())
        } else if unsaved {
            (theme::ACCENT_HOVER, "Unsaved changes".to_owned())
        } else if !Config::path().is_some_and(|p| p.exists()) {
            (
                theme::TEXT_MUTED,
                "Using defaults · nothing saved yet".to_owned(),
            )
        } else {
            (theme::SUCCESS, "All changes saved".to_owned())
        };
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(8.0, 8.0), egui::Sense::hover());
            ui.painter().circle_filled(r.center(), 4.0, dot);
            ui.add(egui::Label::new(RichText::new(text).color(dot)).wrap());
        });
        ui.add_space(10.0);

        row_switch(
            ui,
            "Auto-save",
            "Save a second after every change",
            &mut cfg.auto_save,
        );

        ui.horizontal(|ui| {
            let w = (ui.available_width() - ui.spacing().item_spacing.x) / 2.0;
            if ui
                .add_enabled(unsaved, primary_button("Save now").min_size(vec2(w, 36.0)))
                .clicked()
            {
                *action = Some(SettingsAction::SaveNow);
            }
            if ui
                .add(secondary_button("Reload from file").min_size(vec2(w, 36.0)))
                .on_hover_text("Discard unsaved changes and load the saved file")
                .clicked()
            {
                *action = Some(SettingsAction::Reload);
            }
        });

        ui.add_space(12.0);
        ui.separator();
        ui.add_space(6.0);
        ui.label(
            RichText::new("Config file")
                .small()
                .color(theme::TEXT_MUTED),
        );
        let path = Config::path()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| "Not available on this system".into());
        ui.add(egui::Label::new(RichText::new(path).small().monospace()).wrap());
        ui.add_space(4.0);
        if ui
            .link(
                RichText::new("Open folder")
                    .small()
                    .color(theme::ACCENT_HOVER),
            )
            .clicked()
        {
            crate::config::open_config_folder();
        }
    });
}

fn interface_card(ui: &mut egui::Ui, cfg: &mut Config) {
    card(ui, |ui| {
        title(ui, "Interface", "How the app looks and opens");

        ui.label(RichText::new("Interface size").color(theme::TEXT_MUTED));
        ui.add_space(4.0);
        segmented(
            ui,
            &mut cfg.ui_scale,
            &[
                (0.8, "80%"),
                (0.9, "90%"),
                (1.0, "100%"),
                (1.1, "110%"),
                (1.25, "125%"),
            ],
        );
        ui.add_space(12.0);

        row_switch(
            ui,
            "Remember last page",
            "Open on the page you were last on",
            &mut cfg.remember_section,
        );
    });
}

fn reset_card(ui: &mut egui::Ui, save: &mut SaveState, action: &mut Option<SettingsAction>) {
    card(ui, |ui| {
        title(ui, "Reset", "Put settings back to their defaults");
        for (target, label) in [
            (Reset::Esp, "Reset ESP"),
            (Reset::FreeCam, "Reset Free Cam"),
            (Reset::All, "Reset everything"),
        ] {
            let confirming = save.confirm == Some(target);
            let text = if confirming {
                "Click again to confirm"
            } else {
                label
            };
            let btn = egui::Button::new(RichText::new(text).color(if confirming {
                egui::Color32::WHITE
            } else {
                theme::ERROR
            }))
            .fill(if confirming {
                theme::ERROR.gamma_multiply(0.8)
            } else {
                theme::INPUT
            })
            .stroke(Stroke::new(1.0_f32, theme::ERROR.gamma_multiply(0.4)))
            .min_size(vec2(ui.available_width(), 36.0));

            let resp = ui.add(btn);
            if resp.clicked() {
                if confirming {
                    *action = Some(SettingsAction::Reset(target));
                    save.confirm = None;
                } else {
                    save.confirm = Some(target);
                }
            }
        }
        // Moving the mouse off the buttons cancels a pending confirm.
        if save.confirm.is_some() && !ui.ui_contains_pointer() {
            save.confirm = None;
        }
    });
}

fn about(ui: &mut egui::Ui) {
    ui.label(
        RichText::new(format!("Syncro Engine v{}", env!("CARGO_PKG_VERSION")))
            .small()
            .color(theme::TEXT_MUTED),
    );
}

/// Label + description on the left, switch on the right.
fn row_switch(ui: &mut egui::Ui, label: &str, description: &str, on: &mut bool) {
    ui.horizontal(|ui| {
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
    ui.add_space(10.0);
}

/// Row of equal-width buttons; the one matching `value` is highlighted.
fn segmented(ui: &mut egui::Ui, value: &mut f32, options: &[(f32, &str)]) {
    egui::Frame::new()
        .fill(theme::INPUT)
        .corner_radius(CornerRadius::same(theme::RADIUS))
        .inner_margin(egui::Margin::same(4))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            let n = options.len() as f32;
            let w = (ui.available_width() - 4.0 * (n - 1.0)) / n;
            ui.horizontal(|ui| {
                for &(v, label) in options {
                    let selected = (*value - v).abs() < 0.001;
                    let btn = egui::Button::new(RichText::new(label).small().color(if selected {
                        theme::TEXT
                    } else {
                        theme::TEXT_MUTED
                    }))
                    .fill(if selected {
                        theme::ACCENT_SOFT
                    } else {
                        egui::Color32::TRANSPARENT
                    })
                    .stroke(if selected {
                        Stroke::new(1.0_f32, theme::ACCENT.gamma_multiply(0.6))
                    } else {
                        Stroke::NONE
                    })
                    .corner_radius(CornerRadius::same(6))
                    .min_size(vec2(w, 30.0));
                    if ui.add(btn).clicked() {
                        *value = v;
                    }
                }
            });
        });
}

fn primary_button(text: &str) -> egui::Button<'_> {
    egui::Button::new(RichText::new(text).color(egui::Color32::WHITE))
        .fill(theme::ACCENT)
        .stroke(Stroke::NONE)
}

fn secondary_button(text: &str) -> egui::Button<'_> {
    egui::Button::new(RichText::new(text).color(theme::TEXT_MUTED)).fill(theme::INPUT)
}
