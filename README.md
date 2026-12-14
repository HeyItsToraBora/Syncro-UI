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
- `src/app.rs` – top-level screen switching; `handle()` is where backend calls go
- `src/auth.rs` – sign-in / register screen (UI + input validation only)
- `src/theme.rs` – colors and styling
- `src/assets.rs` – images embedded from `assets/`

The auth screen emits an `AuthRequest` (`Login` / `Register`). There is no backend yet:
any valid submit goes to a placeholder home screen.
