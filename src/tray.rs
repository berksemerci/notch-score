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
        let item_vis = MenuItem::new("Notch Göster / Gizle", true, None);
        let item_theme = MenuItem::new("Koyu / Açık Glass Tema", true, None);
        let item_demo = MenuItem::new("Canlı / Demo Modu Değiştir", true, None);
        let item_refresh = MenuItem::new("Skorları Yenile", true, None);
        let item_quit = MenuItem::new("Çıkış", true, None);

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
            .with_tooltip("NotchScore · Canlı Spor Skorları")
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

/// Procedurally generates a crisp 32x32 Frosted Glass pill tray icon with a live dot.
fn build_glass_tray_icon() -> Option<Icon> {
    let w = 32u32;
    let h = 32u32;
    let mut rgba = vec![0u8; (w * h * 4) as usize];

    for y in 0..h {
        for x in 0..w {
            let idx = ((y * w + x) * 4) as usize;
            let fx = x as f32 + 0.5;
            let fy = y as f32 + 0.5;

            // Rounded pill centered at (16, 16), width 28, height 16, radius 8
            let dx = (fx - 16.0).abs() - 6.0;
            let dy = (fy - 16.0).abs();
            let qx = dx.max(0.0);
            let dist = (qx * qx + dy * dy).sqrt() - 8.0;

            if dist <= 0.5 {
                let aa = (0.5 - dist).clamp(0.0, 1.0);
                // Live dot on the left of the pill
                let dot_dist = ((fx - 10.0).powi(2) + (fy - 16.0).powi(2)).sqrt();
                if dot_dist <= 3.0 {
                    rgba[idx] = 244;
                    rgba[idx + 1] = 63;
                    rgba[idx + 2] = 94;
                    rgba[idx + 3] = (255.0 * aa) as u8;
                } else if dist > -1.3 {
                    // Glass rim highlight
                    rgba[idx] = 226;
                    rgba[idx + 1] = 232;
                    rgba[idx + 2] = 240;
                    rgba[idx + 3] = (230.0 * aa) as u8;
                } else {
                    // Dark glass body with subtle top sheen
                    let sheen = if fy < 15.0 { 28u8 } else { 0u8 };
                    rgba[idx] = 16 + sheen;
                    rgba[idx + 1] = 22 + sheen;
                    rgba[idx + 2] = 36 + sheen;
                    rgba[idx + 3] = (242.0 * aa) as u8;
                }
            }
        }
    }

    Icon::from_rgba(rgba, w, h).ok()
}
