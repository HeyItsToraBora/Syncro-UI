use eframe::egui::{self, Frame, RichText};

use crate::assets::Assets;
use crate::auth::{AuthRequest, AuthScreen};
use crate::theme;

enum Screen {
    Auth(AuthScreen),
    /// Placeholder shown after a successful submit, until real screens exist.
    Home {
        username: String,
    },
}

pub struct SyncroApp {
    assets: Assets,
    screen: Screen,
}

impl SyncroApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        theme::apply(&cc.egui_ctx);
        Self {
            assets: Assets::load(&cc.egui_ctx),
            screen: Screen::Auth(AuthScreen::default()),
        }
    }

    /// No backend yet: every valid submit "succeeds".
    /// Replace this with real calls when the API is ready.
    fn handle(&mut self, req: AuthRequest) {
        let username = match req {
            AuthRequest::Login { username, .. } => username,
            AuthRequest::Register { username, .. } => username,
        };
        self.screen = Screen::Home { username };
    }
}

impl eframe::App for SyncroApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let mut sign_out = false;
        let mut request = None;

        match &mut self.screen {
            Screen::Auth(auth) => request = auth.show(ctx, &self.assets),
            Screen::Home { username } => {
                egui::CentralPanel::default()
                    .frame(Frame::new().fill(theme::BG))
                    .show(ctx, |ui| {
                        ui.vertical_centered(|ui| {
                            ui.add_space(ui.available_height() * 0.4);
                            ui.label(RichText::new(format!("Welcome, {username}")).heading());
                            ui.label(
                                RichText::new("Signed in (UI preview — no backend connected)")
                                    .color(theme::TEXT_MUTED),
                            );
                            ui.add_space(12.0);
                            if ui.button("Sign out").clicked() {
                                sign_out = true;
                            }
                        });
                    });
            }
        }

        if let Some(req) = request {
            self.handle(req);
        }
        if sign_out {
            self.screen = Screen::Auth(AuthScreen::default());
        }
    }
}
