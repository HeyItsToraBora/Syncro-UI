#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")] // no console window in release builds

mod app;
mod assets;
mod auth;
mod config;
mod esp;
mod freecam;
mod home;
mod settings;
mod theme;

fn main() -> eframe::Result {
    let icon = eframe::icon_data::from_png_bytes(assets::FAVICON_PNG).unwrap_or_default();

    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("Syncro Engine")
            .with_app_id(config::APP_ID)
            .with_inner_size([960.0, 740.0])
            .with_min_inner_size([480.0, 600.0])
            .with_icon(icon),
        ..Default::default()
    };

    eframe::run_native(
        config::APP_ID,
        options,
        Box::new(|cc| Ok(Box::new(app::SyncroApp::new(cc)))),
    )
}
