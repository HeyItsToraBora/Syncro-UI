# Syncro-UI

Desktop client for Syncro Engine, built with [egui](https://github.com/emilk/egui) / eframe.

## Run

```bash
cargo run            # debug
cargo run --release  # small, optimized build
```

Requires Rust 1.85+ (edition 2024).

## Layout

- `src/main.rs` – window setup (title, size, icon)
- `src/app.rs` – top-level screen switching; `handle_auth()` is where backend calls go
- `src/auth.rs` – sign-in / register screen (UI + input validation only)
- `src/home.rs` – main screen after sign-in: sidebar (ESP, Free Cam, Hawk Eye) + content area
- `src/esp.rs` – ESP section: master switch; players (+ Draw dropdown), loot rarities (+ Types dropdown), vehicles (car models grouped by tier, Draw dropdown), world objects; each card has its own switch and can be minimized; max distances and per-option colors (`EspSettings`)
- `src/settings.rs` – Settings page: save / reload / auto-save, resets, interface size
- `src/config.rs` – `Config` (all user settings) and saving it as JSON
- `src/freecam.rs` – Free Cam section: master switch, rebindable toggle key, movement, camera and display settings (`FreeCamSettings`)
- `src/theme.rs` – colors and styling
- `src/assets.rs` – images embedded from `assets/`

Settings are saved to `%APPDATA%\Syncro Engine\data\config.json` on Windows
(auto-saved a second after each change, and on exit / sign-out).

The auth screen emits an `AuthRequest` (`Login` / `Register`). There is no backend yet:
any valid submit goes to a placeholder home screen.
