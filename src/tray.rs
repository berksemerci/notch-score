use tray_icon::menu::{Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayAction {
    ToggleVisibility,
    ToggleTheme,
    ToggleDemo,
    RefreshNow,
    Quit,
}

pub struct AppTray {
    _tray_icon: TrayIcon,
    id_toggle_vis: MenuId,
    id_toggle_theme: MenuId,
    id_toggle_demo: MenuId,
    id_refresh: MenuId,
    id_quit: MenuId,
}

impl AppTray {
    pub fn try_new() -> Option<Self> {
        let menu = Menu::new();
        let item_vis = MenuItem::new("Show / Hide Notch", true, None);
        let item_theme = MenuItem::new("Toggle Dark / Light Glass", true, None);
        let item_demo = MenuItem::new("Toggle Live / Demo Mode", true, None);
        let item_refresh = MenuItem::new("Refresh Scores", true, None);
        let item_quit = MenuItem::new("Quit NotchScore", true, None);

        let id_toggle_vis = item_vis.id().clone();
        let id_toggle_theme = item_theme.id().clone();
        let id_toggle_demo = item_demo.id().clone();
        let id_refresh = item_refresh.id().clone();
        let id_quit = item_quit.id().clone();

        let _ = menu.append(&item_vis);
        let _ = menu.append(&item_theme);
        let _ = menu.append(&item_demo);
        let _ = menu.append(&item_refresh);
        let _ = menu.append(&PredefinedMenuItem::separator());
        let _ = menu.append(&item_quit);

        let icon = build_glass_tray_icon()?;
        let tray_icon = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip("NotchScore · Live Sports Scores")
            .with_icon(icon)
            .build()
            .ok()?;

        Some(Self {
            _tray_icon: tray_icon,
            id_toggle_vis,
            id_toggle_theme,
            id_toggle_demo,
            id_refresh,
            id_quit,
        })
    }

    pub fn poll_action(&self) -> Option<TrayAction> {
        let ev = MenuEvent::receiver().try_recv().ok()?;
        if ev.id == self.id_toggle_vis {
            Some(TrayAction::ToggleVisibility)
        } else if ev.id == self.id_toggle_theme {
            Some(TrayAction::ToggleTheme)
        } else if ev.id == self.id_toggle_demo {
            Some(TrayAction::ToggleDemo)
        } else if ev.id == self.id_refresh {
            Some(TrayAction::RefreshNow)
        } else if ev.id == self.id_quit {
            Some(TrayAction::Quit)
        } else {
            None
        }
    }
}

/// Loads the embedded custom NotchScore Frosted Glass icon for the system tray / menu bar.
fn build_glass_tray_icon() -> Option<Icon> {
    let png_bytes = include_bytes!("../assets/icon_64.png");
    let icon_data = eframe::icon_data::from_png_bytes(png_bytes).ok()?;
    Icon::from_rgba(icon_data.rgba, icon_data.width, icon_data.height).ok()
}
