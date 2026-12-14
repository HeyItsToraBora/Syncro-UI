//! Images bundled into the binary at compile time.

use eframe::egui::{self, ColorImage, TextureHandle, TextureOptions};

pub const FAVICON_PNG: &[u8] = include_bytes!("../assets/favicon.png");
pub const MARK_PNG: &[u8] = include_bytes!("../assets/syncro-mark.png");

/// GPU textures, uploaded once at startup.
pub struct Assets {
    pub mark: TextureHandle,
}

impl Assets {
    pub fn load(ctx: &egui::Context) -> Self {
        Self {
            mark: load_png(ctx, "syncro-mark", MARK_PNG),
        }
    }
}

fn load_png(ctx: &egui::Context, name: &str, bytes: &[u8]) -> TextureHandle {
    let img = image::load_from_memory(bytes)
        .expect("bundled PNG should decode")
        .to_rgba8();
    let size = [img.width() as usize, img.height() as usize];
    let color = ColorImage::from_rgba_unmultiplied(size, img.as_raw());
    ctx.load_texture(name, color, TextureOptions::LINEAR)
}
