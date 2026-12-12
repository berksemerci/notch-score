mod config;
mod sports;

use std::sync::Mutex;
use std::time::Duration;

use config::AppConfig;
use serde::Serialize;
use serde_json::Value;
use sports::{PollerCommand, SportsPoller, SportsSnapshot};
use tauri::{
    AppHandle, Emitter, LogicalPosition, LogicalSize, Manager, Position, Size, State,
    image::Image,
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
};

const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
const GITHUB_RELEASES_API: &str =
    "https://api.github.com/repos/berksemerci/notch-score/releases/latest";
const GITHUB_RELEASES_PAGE: &str = "https://github.com/berksemerci/notch-score/releases";

struct AppState {
    config: Mutex<AppConfig>,
    poller: SportsPoller,
}

#[derive(Debug, Clone, Serialize)]
pub struct UpdateCheckResult {
    pub current_version: String,
    pub latest_version: String,
    pub has_update: bool,
    pub release_url: String,
    pub error: Option<String>,
}

#[tauri::command]
fn get_config(state: State<'_, AppState>) -> AppConfig {
    state.config.lock().map(|g| g.clone()).unwrap_or_default()
}

#[tauri::command]
fn save_config(state: State<'_, AppState>, config: AppConfig) {
    config.save();
    state
        .poller
        .send(PollerCommand::SetIntervalSecs(config.refresh_interval_secs));
    state.poller.send(PollerCommand::SetFilters {
        sports: config.enabled_sports.clone(),
        leagues: config.enabled_leagues.clone(),
    });
    if let Ok(mut guard) = state.config.lock() {
        *guard = config;
    }
}

#[tauri::command]
fn get_snapshot(state: State<'_, AppState>) -> SportsSnapshot {
    state.poller.snapshot()
}

#[tauri::command]
fn refresh_scores(state: State<'_, AppState>) {
    state.poller.send(PollerCommand::RefreshNow);
}

#[tauri::command]
fn check_for_updates() -> UpdateCheckResult {
    let agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(8))
        .user_agent("NotchScore-Updater/0.2")
        .build();

    match agent.get(GITHUB_RELEASES_API).call() {
        Ok(resp) => match resp.into_json::<Value>() {
            Ok(json) => {
                let tag = json
                    .get("tag_name")
                    .and_then(|v| v.as_str())
                    .unwrap_or(CURRENT_VERSION)
                    .trim_start_matches('v')
                    .to_string();
                let url = json
                    .get("html_url")
                    .and_then(|v| v.as_str())
                    .unwrap_or(GITHUB_RELEASES_PAGE)
                    .to_string();
                let has_update = is_newer_version(&tag, CURRENT_VERSION);
                UpdateCheckResult {
                    current_version: CURRENT_VERSION.to_string(),
                    latest_version: tag,
                    has_update,
                    release_url: url,
                    error: None,
                }
            }
            Err(e) => UpdateCheckResult {
                current_version: CURRENT_VERSION.to_string(),
                latest_version: CURRENT_VERSION.to_string(),
                has_update: false,
                release_url: GITHUB_RELEASES_PAGE.to_string(),
                error: Some(format!("Parse error: {}", e)),
            },
        },
        Err(e) => UpdateCheckResult {
            current_version: CURRENT_VERSION.to_string(),
            latest_version: CURRENT_VERSION.to_string(),
            has_update: false,
            release_url: GITHUB_RELEASES_PAGE.to_string(),
            error: Some(format!("Network error: {}", e)),
        },
    }
}

fn is_newer_version(latest: &str, current: &str) -> bool {
    let parse = |s: &str| -> (u32, u32, u32) {
        let mut parts = s.split('.').filter_map(|p| p.parse::<u32>().ok());
        (
            parts.next().unwrap_or(0),
            parts.next().unwrap_or(0),
            parts.next().unwrap_or(0),
        )
    };
    parse(latest) > parse(current)
}

#[tauri::command]
fn open_external_url(url: String) {
    if !url.starts_with("https://") && !url.starts_with("http://") {
        return;
    }
    #[cfg(target_os = "windows")]
    {
        let _ = std::process::Command::new("cmd")
            .args(["/C", "start", "", &url])
            .spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open").arg(&url).spawn();
    }
    #[cfg(target_os = "linux")]
    {
        let _ = std::process::Command::new("xdg-open").arg(&url).spawn();
    }
}

#[tauri::command]
fn set_notch_size(app: AppHandle, width: f64, height: f64) {
    position_top_center(&app, width, height);
}

#[tauri::command]
fn quit_app(app: AppHandle) {
    app.exit(0);
}

fn position_top_center(app: &AppHandle, width: f64, height: f64) {
    let Some(win) = app.get_webview_window("main") else {
        return;
    };
    let _ = win.set_size(Size::Logical(LogicalSize::new(width, height)));
    if let Ok(Some(monitor)) = win.current_monitor() {
        let scale = monitor.scale_factor();
        let screen_w = monitor.size().width as f64 / scale;
        let x = ((screen_w - width) * 0.5).max(0.0);
        let _ = win.set_position(Position::Logical(LogicalPosition::new(x, 0.0)));
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let initial_config = AppConfig::load();
            let poller = SportsPoller::start(
                initial_config.refresh_interval_secs,
                initial_config.enabled_sports.clone(),
                initial_config.enabled_leagues.clone(),
                app.handle().clone(),
            );

            app.manage(AppState {
                config: Mutex::new(initial_config),
                poller,
            });

            position_top_center(app.handle(), 296.0, 42.0);

            let show_hide =
                MenuItem::with_id(app, "toggle_vis", "Show / Hide Notch", true, None::<&str>)?;
            let theme_item = MenuItem::with_id(
                app,
                "toggle_theme",
                "Toggle Dark / Light Glass",
                true,
                None::<&str>,
            )?;
            let refresh_item =
                MenuItem::with_id(app, "refresh", "Refresh Scores", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "Quit NotchScore", true, None::<&str>)?;

            let menu = Menu::with_items(app, &[&show_hide, &theme_item, &refresh_item, &quit_item])?;

            let mut tray_builder = TrayIconBuilder::new()
                .menu(&menu)
                .tooltip("NotchScore · Live Sports Scores")
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "toggle_vis" => {
                        if let Some(win) = app.get_webview_window("main") {
                            if win.is_visible().unwrap_or(true) {
                                let _ = win.hide();
                            } else {
                                let _ = win.show();
                            }
                        }
                    }
                    "toggle_theme" => {
                        let _ = app.emit("tray-action", "toggle_theme");
                    }
                    "refresh" => {
                        if let Some(state) = app.try_state::<AppState>() {
                            state.poller.send(PollerCommand::RefreshNow);
                        }
                    }
                    "quit" => app.exit(0),
                    _ => {}
                });

            if let Ok(icon) = Image::from_bytes(include_bytes!("../../assets/icon_64.png")) {
                tray_builder = tray_builder.icon(icon);
            }
            let _ = tray_builder.build(app)?;

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_config,
            save_config,
            get_snapshot,
            refresh_scores,
            check_for_updates,
            open_external_url,
            set_notch_size,
            quit_app
        ])
        .run(tauri::generate_context!())
        .expect("error while running NotchScore");
}
