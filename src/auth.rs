//! Login / register screen. UI only: submitting returns an [`AuthRequest`]
//! for the caller to handle. No network or storage happens here.

use eframe::egui::{
    self, Button, CornerRadius, Frame, Margin, RichText, Sense, Stroke, TextEdit, vec2,
};

use crate::assets::Assets;
use crate::theme;

const CARD_WIDTH: f32 = 380.0;

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum Mode {
    #[default]
    Login,
    Register,
}

/// What the user submitted. Hook your backend up to this later.
#[allow(dead_code)] // fields will be read once a backend exists
#[derive(Debug, Clone)]
pub enum AuthRequest {
    Login {
        username: String,
        password: String,
    },
    Register {
        username: String,
        email: String,
        password: String,
    },
}

#[derive(Default)]
struct FieldErrors {
    username: Option<String>,
    email: Option<String>,
    password: Option<String>,
}

impl FieldErrors {
    fn is_empty(&self) -> bool {
        self.username.is_none() && self.email.is_none() && self.password.is_none()
    }
}

#[derive(Default)]
pub struct AuthScreen {
    mode: Mode,
    username: String,
    email: String,
    password: String,
    show_password: bool,
    errors: FieldErrors,
    /// Set by the app to show a message under the button (e.g. "Invalid credentials").
    pub status: Option<(String, bool)>, // (message, is_error)
}

impl AuthScreen {
    pub fn show(&mut self, ctx: &egui::Context, assets: &Assets) -> Option<AuthRequest> {
        let mut request = None;

        egui::CentralPanel::default()
            .frame(Frame::new().fill(theme::BG))
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        // Vertically center the card when there's room.
                        let card_h = ui.ctx().memory(|m| {
                            m.data
                                .get_temp::<f32>(egui::Id::new("auth_card_h"))
                                .unwrap_or(520.0)
                        });
                        let top = ((ui.available_height() - card_h) * 0.5).max(24.0);
                        ui.add_space(top);

                        ui.vertical_centered(|ui| {
                            let resp = self.card(ui, assets, &mut request);
                            let h = resp.rect.height();
                            if (h - card_h).abs() > 0.5 {
                                // Card size changed (mode switch, errors): re-center next frame.
                                ui.ctx().memory_mut(|m| {
                                    m.data.insert_temp(egui::Id::new("auth_card_h"), h)
                                });
                                ui.ctx().request_repaint();
                            }
                        });
                        ui.add_space(24.0);
                    });
            });

        request
    }

    fn card(
        &mut self,
        ui: &mut egui::Ui,
        assets: &Assets,
        request: &mut Option<AuthRequest>,
    ) -> egui::Response {
        Frame::new()
            .fill(theme::CARD)
            .stroke(Stroke::new(1.0_f32, theme::CARD_BORDER))
            .corner_radius(CornerRadius::same(14))
            .inner_margin(Margin::same(32))
            .show(ui, |ui| {
                ui.set_width(CARD_WIDTH);
                // Parent is centered; form content should be left-aligned.
                ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                    ui.vertical_centered(|ui| {
                        ui.add(
                            egui::Image::from_texture(egui::load::SizedTexture::from_handle(
                                &assets.mark,
                            ))
                            .fit_to_exact_size(vec2(84.0, 80.0)),
                        );
                        ui.add_space(6.0);
                        ui.label(RichText::new("Syncro Engine").heading().strong());
                        let sub = match self.mode {
                            Mode::Login => "Sign in to your account",
                            Mode::Register => "Create a new account",
                        };
                        ui.label(RichText::new(sub).color(theme::TEXT_MUTED));
                    });

                    ui.add_space(18.0);
                    self.mode_tabs(ui);
                    ui.add_space(14.0);

                    let mut submit = false;

                    submit |= field(
                        ui,
                        "Username",
                        &mut self.username,
                        "your_username",
                        false,
                        self.errors.username.as_deref(),
                    );

                    if self.mode == Mode::Register {
                        submit |= field(
                            ui,
                            "Email",
                            &mut self.email,
                            "you@example.com",
                            false,
                            self.errors.email.as_deref(),
                        );
                    }

                    submit |= self.password_field(ui);

                    ui.add_space(10.0);
                    let label = match self.mode {
                        Mode::Login => "Sign in",
                        Mode::Register => "Create account",
                    };
                    if primary_button(ui, label).clicked() {
                        submit = true;
                    }

                    if submit {
                        *request = self.try_submit();
                    }

                    if let Some((msg, is_err)) = &self.status {
                        ui.add_space(4.0);
                        let color = if *is_err {
                            theme::ERROR
                        } else {
                            theme::SUCCESS
                        };
                        ui.vertical_centered(|ui| ui.label(RichText::new(msg).color(color)));
                    }

                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        let (q, link) = match self.mode {
                            Mode::Login => ("Don't have an account?", "Register"),
                            Mode::Register => ("Already have an account?", "Sign in"),
                        };
                        // Center the row manually.
                        let w = ui
                            .painter()
                            .layout_no_wrap(
                                format!("{q} {link}"),
                                egui::TextStyle::Body.resolve(ui.style()),
                                theme::TEXT,
                            )
                            .size()
                            .x;
                        ui.add_space(((ui.available_width() - w) * 0.5 - 4.0).max(0.0));
                        ui.label(RichText::new(q).color(theme::TEXT_MUTED));
                        if ui.link(link).clicked() {
                            self.switch_mode(match self.mode {
                                Mode::Login => Mode::Register,
                                Mode::Register => Mode::Login,
                            });
                        }
                    });
                });
            })
            .response
    }

    fn mode_tabs(&mut self, ui: &mut egui::Ui) {
        Frame::new()
            .fill(theme::INPUT)
            .corner_radius(CornerRadius::same(theme::RADIUS))
            .inner_margin(Margin::same(4))
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                let w = (ui.available_width() - 4.0) / 2.0;
                ui.horizontal(|ui| {
                    for (mode, text) in [(Mode::Login, "Sign in"), (Mode::Register, "Register")] {
                        let selected = self.mode == mode;
                        let btn = Button::new(RichText::new(text).color(if selected {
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
                        .min_size(vec2(w, 32.0));
                        if ui.add(btn).clicked() && !selected {
                            self.switch_mode(mode);
                        }
                    }
                });
            });
    }

    /// Returns true if Enter was pressed in the field.
    fn password_field(&mut self, ui: &mut egui::Ui) -> bool {
        ui.label(RichText::new("Password").color(theme::TEXT_MUTED).small());
        let mut enter = false;
        ui.horizontal(|ui| {
            let toggle_w = 60.0;
            let hint = match self.mode {
                Mode::Login => "Your password",
                Mode::Register => "At least 8 characters",
            };
            let edit = TextEdit::singleline(&mut self.password)
                .password(!self.show_password)
                .hint_text(RichText::new(hint).color(theme::TEXT_MUTED.gamma_multiply(0.6)))
                .margin(Margin::symmetric(10, 8))
                .desired_width(
                    // desired_width excludes the 10px left/right margins
                    ui.available_width() - toggle_w - ui.spacing().item_spacing.x - 20.0,
                );
            let resp = ui.add(edit);
            enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));

            let text = if self.show_password { "Hide" } else { "Show" };
            if ui
                .add(
                    Button::new(RichText::new(text).small().color(theme::TEXT_MUTED))
                        .fill(theme::INPUT)
                        .min_size(vec2(toggle_w, resp.rect.height())),
                )
                .clicked()
            {
                self.show_password = !self.show_password;
            }
        });
        error_line(ui, self.errors.password.as_deref());
        enter
    }

    fn switch_mode(&mut self, mode: Mode) {
        self.mode = mode;
        self.errors = FieldErrors::default();
        self.status = None;
        self.password.clear();
    }

    fn try_submit(&mut self) -> Option<AuthRequest> {
        self.status = None;
        self.errors = self.validate();
        if !self.errors.is_empty() {
            return None;
        }
        let username = self.username.trim().to_owned();
        let password = self.password.clone();
        Some(match self.mode {
            Mode::Login => AuthRequest::Login { username, password },
            Mode::Register => AuthRequest::Register {
                username,
                email: self.email.trim().to_owned(),
                password,
            },
        })
    }

    fn validate(&self) -> FieldErrors {
        let mut e = FieldErrors::default();
        let username = self.username.trim();

        match self.mode {
            Mode::Login => {
                if username.is_empty() {
                    e.username = Some("Enter your username".into());
                }
                if self.password.is_empty() {
                    e.password = Some("Enter your password".into());
                }
            }
            Mode::Register => {
                e.username = validate_username(username);
                e.email = validate_email(self.email.trim());
                if self.password.chars().count() < 8 {
                    e.password = Some("Password must be at least 8 characters".into());
                }
            }
        }
        e
    }
}

fn validate_username(u: &str) -> Option<String> {
    let len = u.chars().count();
    if len == 0 {
        Some("Choose a username".into())
    } else if !(3..=32).contains(&len) {
        Some("Username must be 3–32 characters".into())
    } else if !u
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.')
    {
        Some("Use only letters, numbers, _ and .".into())
    } else {
        None
    }
}

fn validate_email(email: &str) -> Option<String> {
    if email.is_empty() {
        return Some("Email is required".into());
    }
    let ok = match email.split_once('@') {
        Some((local, domain)) => {
            !local.is_empty()
                && !domain.contains('@')
                && !email.contains(char::is_whitespace)
                && domain
                    .rsplit_once('.')
                    .is_some_and(|(name, tld)| !name.is_empty() && tld.len() >= 2)
        }
        None => false,
    };
    (!ok).then(|| "Enter a valid email address".into())
}

/// Labeled single-line input. Returns true if Enter was pressed in it.
fn field(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut String,
    hint: &str,
    password: bool,
    error: Option<&str>,
) -> bool {
    ui.label(RichText::new(label).color(theme::TEXT_MUTED).small());
    let resp = ui.add(
        TextEdit::singleline(value)
            .password(password)
            .hint_text(RichText::new(hint).color(theme::TEXT_MUTED.gamma_multiply(0.6)))
            .margin(Margin::symmetric(10, 8))
            .desired_width(f32::INFINITY),
    );
    error_line(ui, error);
    resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))
}

fn error_line(ui: &mut egui::Ui, error: Option<&str>) {
    if let Some(msg) = error {
        ui.label(RichText::new(msg).color(theme::ERROR).small());
    }
    ui.add_space(2.0);
}

fn primary_button(ui: &mut egui::Ui, text: &str) -> egui::Response {
    let size = vec2(ui.available_width(), 42.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    if ui.is_rect_visible(rect) {
        let fill = if resp.is_pointer_button_down_on() {
            theme::ACCENT.gamma_multiply(0.85)
        } else if resp.hovered() {
            theme::ACCENT_HOVER
        } else {
            theme::ACCENT
        };
        ui.painter()
            .rect_filled(rect, CornerRadius::same(theme::RADIUS), fill);
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            text,
            egui::FontId::proportional(15.5),
            egui::Color32::WHITE,
        );
    }
    resp
}
