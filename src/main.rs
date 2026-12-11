#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod config;
mod platform;
mod sports;
mod tray;
mod ui;

use app::{COMPACT_WIN_H, COMPACT_WIN_W, NotchScoreApp};
use egui::{ViewportBuilder, WindowLevel};

fn main() -> eframe::Result<()> {
    let initial_screen_w = platform::primary_monitor_logical_width(1.0);
    let initial_x = ((initial_screen_w - COMPACT_WIN_W) * 0.5).max(0.0);

    #[allow(unused_mut)]
    let mut viewport = ViewportBuilder::default()
        .with_title("NotchScore")
        .with_inner_size([COMPACT_WIN_W, COMPACT_WIN_H])
        .with_position([initial_x, 0.0])
        .with_decorations(false)
        .with_transparent(true)
        .with_resizable(false)
        .with_taskbar(false)
        .with_window_level(WindowLevel::AlwaysOnTop);

    if let Ok(icon) = eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon_64.png")) {
        viewport = viewport.with_icon(std::sync::Arc::new(icon));
    }

    #[cfg(target_os = "macos")]
    {
        viewport = viewport
            .with_title_shown(false)
            .with_titlebar_buttons_shown(false)
            .with_titlebar_shown(false)
            .with_fullsize_content_view(true);
    }

    let native_options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "NotchScore",
        native_options,
        Box::new(|cc| Ok(Box::new(NotchScoreApp::new(cc)))),
    )
}
