use eframe::egui;

use crate::assets::Assets;
use crate::auth::{AuthRequest, AuthScreen};
use crate::home::{HomeAction, HomeScreen};
use crate::theme;

enum Screen {
    Auth(AuthScreen),
    Home(HomeScreen),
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
    fn handle_auth(&mut self, req: AuthRequest) {
        let username = match req {
            AuthRequest::Login { username, .. } => username,
            AuthRequest::Register { username, .. } => username,
        };
        self.screen = Screen::Home(HomeScreen::new(username));
    }
}

impl eframe::App for SyncroApp {
    /// Closing the window: keep unsaved changes if auto-save is on.
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if let Screen::Home(home) = &mut self.screen {
            home.save_if_needed();
        }
    }

    /// We save our own JSON file; don't let eframe write its own state file.
    fn persist_egui_memory(&self) -> bool {
        false
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        match &mut self.screen {
            Screen::Auth(auth) => {
                if let Some(req) = auth.show(ctx, &self.assets) {
                    self.handle_auth(req);
                }
            }
            Screen::Home(home) => {
                if let Some(HomeAction::SignOut) = home.show(ctx, &self.assets) {
                    ctx.set_zoom_factor(1.0);
                    self.screen = Screen::Auth(AuthScreen::default());
                }
            }
        }
    }
}
