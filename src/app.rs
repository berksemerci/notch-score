use std::collections::HashMap;
use std::time::{Duration, Instant};

use egui::{
    Align2, Area, Color32, Context, Id, Order, Pos2, Rect, Sense, TextureHandle, Vec2,
    ViewportCommand,
};

use crate::config::AppConfig;
use crate::platform::{
    apply_native_glass_backdrop, apply_notch_clip_region, primary_monitor_logical_width,
};
use crate::sports::{DataSourceMode, PollerCommand, Sport, SportMatch, SportsPoller};
use crate::tray::{AppTray, TrayAction};
use crate::ui::drawer::render_expanded_drawer;
use crate::ui::notch::paint_compact_notch;
use crate::ui::spring::Spring;
use crate::ui::theme::{GlassPalette, create_frosted_noise_texture, draw_glass_surface};

pub const COMPACT_PILL_W: f32 = 290.0;
pub const COMPACT_PILL_H: f32 = 34.0;
pub const EXPANDED_CARD_W: f32 = 416.0;
pub const EXPANDED_CARD_H: f32 = 434.0;

pub const COMPACT_WIN_W: f32 = 304.0;
pub const COMPACT_WIN_H: f32 = 40.0;
pub const EXPANDED_WIN_W: f32 = 420.0;
pub const EXPANDED_WIN_H: f32 = 438.0;

pub struct NotchScoreApp {
    config: AppConfig,
    poller: SportsPoller,
    tray: Option<AppTray>,

    matches: Vec<SportMatch>,
    last_scores: HashMap<String, String>,
    selected_sport: Option<Sport>,
    selected_match_id: Option<String>,
    updated_at: String,
    status_note: Option<String>,
    is_demo_active: bool,

    // UI State
    is_expanded: bool,
    is_pinned_open: bool,
    show_settings: bool,
    is_visible: bool,
    window_is_large: bool,
    last_pointer_inside: Instant,
    last_cycle_at: Instant,
    last_frame: Instant,
    last_positioned_margin: f32,

    // Glass rendering & native window state
    noise_tex: TextureHandle,
    native_glass_applied_light: Option<bool>,
    last_clip_region: Option<(i32, i32, i32, i32, i32)>,

    // Springs
    expand_spring: Spring,
    hover_spring: Spring,
    theme_spring: Spring,
    flash_strength: f32,
    flash_rgb: [u8; 3],
}

impl NotchScoreApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let config = AppConfig::load();
        let theme_t = config.theme.target_t();
        let is_demo_active = config.data_mode == DataSourceMode::Demo;

        let poller = SportsPoller::start(
            config.data_mode,
            config.refresh_interval_secs,
            config.enabled_sports.clone(),
            cc.egui_ctx.clone(),
        );
        let tray = AppTray::try_new();
        let noise_tex = create_frosted_noise_texture(&cc.egui_ctx);

        let mut app = Self {
            config,
            poller,
            tray,
            matches: Vec::new(),
            last_scores: HashMap::new(),
            selected_sport: None,
            selected_match_id: None,
            updated_at: "--:--:--".to_string(),
            status_note: Some("Connecting...".to_string()),
            is_demo_active,
            is_expanded: false,
            is_pinned_open: false,
            show_settings: false,
            is_visible: true,
            window_is_large: false,
            last_pointer_inside: Instant::now(),
            last_cycle_at: Instant::now(),
            last_frame: Instant::now(),
            last_positioned_margin: -1.0,
            noise_tex,
            native_glass_applied_light: None,
            last_clip_region: None,
            expand_spring: Spring::new(0.0, 290.0, 25.0),
            hover_spring: Spring::new(0.0, 320.0, 26.0),
            theme_spring: Spring::new(theme_t, 180.0, 22.0),
            flash_strength: 0.0,
            flash_rgb: [52, 211, 153],
        };

        app.position_window(&cc.egui_ctx, false);
        app
    }

    fn position_window(&mut self, ctx: &Context, large: bool) {
        let ppp = ctx.pixels_per_point();
        let screen_w = primary_monitor_logical_width(ppp);
        let (win_w, win_h) = if large {
            (EXPANDED_WIN_W, EXPANDED_WIN_H)
        } else {
            (COMPACT_WIN_W, COMPACT_WIN_H)
        };
        let x = ((screen_w - win_w) * 0.5).max(0.0);
        let y = self.config.top_margin_px.max(0.0);

        ctx.send_viewport_cmd(ViewportCommand::InnerSize(Vec2::new(win_w, win_h)));
        ctx.send_viewport_cmd(ViewportCommand::OuterPosition(Pos2::new(x, y)));
        self.window_is_large = large;
        self.last_positioned_margin = self.config.top_margin_px;
    }

    fn apply_poller_updates(&mut self) {
        if let Some(update) = self.poller.poll_latest() {
            // Detect live score changes for goal/score flash animation
            for m in &update.matches {
                let sig = m.score_signature();
                if let Some(prev) = self.last_scores.get(&m.id) {
                    if prev != &sig && m.status.is_active() {
                        self.flash_strength = 1.0;
                        self.flash_rgb = m.sport.accent_rgb();
                    }
                }
                self.last_scores.insert(m.id.clone(), sig);
            }

            self.matches = update.matches;
            self.updated_at = update.updated_at;
            self.is_demo_active = update.is_demo_fallback;
            self.status_note = update.status_note;

            // Keep selected match valid, or pick best live/favorite match
            let still_exists = self
                .selected_match_id
                .as_ref()
                .is_some_and(|id| self.matches.iter().any(|m| &m.id == id));
            if !still_exists {
                self.selected_match_id = self.pick_default_match_id();
            }
        }
    }

    fn pick_default_match_id(&self) -> Option<String> {
        // Prefer a favorited live match, then any live match, then first match
        if let Some(fav_live) = self
            .matches
            .iter()
            .find(|m| m.status.is_active() && self.config.favorites.contains(&m.id))
        {
            return Some(fav_live.id.clone());
        }
        if let Some(live) = self.matches.iter().find(|m| m.status.is_active()) {
            return Some(live.id.clone());
        }
        self.matches.first().map(|m| m.id.clone())
    }

    fn filtered_matches(&self) -> Vec<&SportMatch> {
        self.matches
            .iter()
            .filter(|m| self.selected_sport.is_none_or(|s| m.sport == s))
            .collect()
    }

    fn current_featured_match(&self) -> Option<&SportMatch> {
        if let Some(id) = &self.selected_match_id {
            if let Some(m) = self.matches.iter().find(|m| &m.id == id) {
                return Some(m);
            }
        }
        self.filtered_matches()
            .first()
            .copied()
            .or_else(|| self.matches.first())
    }

    fn cycle_match(&mut self, delta: isize) {
        let list = self.filtered_matches();
        if list.is_empty() {
            return;
        }
        let cur_idx = self
            .selected_match_id
            .as_ref()
            .and_then(|id| list.iter().position(|m| &m.id == id))
            .unwrap_or(0);
        let len = list.len() as isize;
        let next_idx = ((cur_idx as isize + delta).rem_euclid(len)) as usize;
        self.selected_match_id = Some(list[next_idx].id.clone());
        self.last_cycle_at = Instant::now();
    }

    fn handle_tray_actions(&mut self, ctx: &Context) {
        let Some(tray) = &self.tray else {
            return;
        };
        while let Some(action) = tray.poll_action() {
            match action {
                TrayAction::ToggleVisibility => {
                    self.is_visible = !self.is_visible;
                    ctx.send_viewport_cmd(ViewportCommand::Visible(self.is_visible));
                }
                TrayAction::ToggleTheme => {
                    self.config.theme = self.config.theme.toggle();
                    self.theme_spring.set_target(self.config.theme.target_t());
                    self.config.save();
                }
                TrayAction::ToggleDemo => {
                    self.config.data_mode = match self.config.data_mode {
                        DataSourceMode::LiveApi => DataSourceMode::Demo,
                        DataSourceMode::Demo => DataSourceMode::LiveApi,
                    };
                    self.poller.send(PollerCommand::SetMode(self.config.data_mode));
                    self.config.save();
                }
                TrayAction::RefreshNow => {
                    self.poller.send(PollerCommand::RefreshNow);
                }
                TrayAction::Quit => {
                    self.poller.send(PollerCommand::Shutdown);
                    ctx.send_viewport_cmd(ViewportCommand::Close);
                }
            }
        }
    }

    fn apply_egui_visuals(ctx: &Context, palette: &GlassPalette) {
        let mut visuals = if palette.is_light {
            egui::Visuals::light()
        } else {
            egui::Visuals::dark()
        };
        visuals.panel_fill = Color32::TRANSPARENT;
        visuals.window_fill = Color32::TRANSPARENT;
        visuals.widgets.noninteractive.fg_stroke.color = palette.text_primary;
        visuals.widgets.inactive.bg_fill = palette.pill_bg;
        visuals.widgets.hovered.bg_fill = palette.card_bg_hover;
        visuals.widgets.active.bg_fill = palette.pill_active_bg;
        ctx.set_visuals(visuals);
    }
}

impl eframe::App for NotchScoreApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        // Pure transparent canvas so only the Frosted Glass notch/card is visible
        [0.0, 0.0, 0.0, 0.0]
    }

    fn update(&mut self, ctx: &Context, frame: &mut eframe::Frame) {
        let now = Instant::now();
        let dt = (now - self.last_frame).as_secs_f32().clamp(0.001, 0.05);
        self.last_frame = now;

        self.apply_poller_updates();
        self.handle_tray_actions(ctx);

        // Auto-cycle live matches when collapsed
        if !self.is_expanded && self.config.auto_cycle_secs > 0 {
            if now.duration_since(self.last_cycle_at)
                >= Duration::from_secs(self.config.auto_cycle_secs)
            {
                let live_count = self.matches.iter().filter(|m| m.status.is_active()).count();
                if live_count > 1 {
                    self.cycle_match(1);
                } else {
                    self.last_cycle_at = now;
                }
            }
        }

        // Update spring targets
        self.expand_spring
            .set_target(if self.is_expanded { 1.0 } else { 0.0 });
        self.theme_spring.set_target(self.config.theme.target_t());

        let mut animating = self.expand_spring.update(dt);
        animating |= self.hover_spring.update(dt);
        animating |= self.theme_spring.update(dt);

        if self.flash_strength > 0.001 {
            self.flash_strength = (self.flash_strength - dt * 0.75).max(0.0);
            animating = true;
        }

        // Resize transparent viewport cleanly around the animated glass notch
        if self.is_expanded && !self.window_is_large {
            self.position_window(ctx, true);
        } else if !self.is_expanded
            && self.window_is_large
            && self.expand_spring.value < 0.03
            && self.expand_spring.is_settled()
        {
            self.position_window(ctx, false);
        } else if (self.last_positioned_margin - self.config.top_margin_px).abs() > 0.5 {
            self.position_window(ctx, self.window_is_large);
        }

        let palette = GlassPalette::from_lerp(self.theme_spring.value, self.config.glass_opacity);
        Self::apply_egui_visuals(ctx, &palette);

        // Apply native OS frosted glass blur & eliminate Windows 11 DWM border/corner artifacts
        if self.native_glass_applied_light != Some(palette.is_light) {
            apply_native_glass_backdrop(frame, palette.is_light);
            self.native_glass_applied_light = Some(palette.is_light);
        }

        let t = self.expand_spring.value.clamp(0.0, 1.0);
        let hover_boost = self.hover_spring.value * (1.0 - t);

        let cur_w = COMPACT_PILL_W + (EXPANDED_CARD_W - COMPACT_PILL_W) * t + hover_boost * 8.0;
        let cur_h = COMPACT_PILL_H + (EXPANDED_CARD_H - COMPACT_PILL_H) * t + hover_boost * 2.0;
        let bottom_radius = 18.0 + (26.0 - 18.0) * t;

        // Flush at top = 0 (flat top edge seamlessly attached to the top bezel)
        let screen_rect = ctx.screen_rect();
        let pill_rect = Rect::from_min_size(
            Pos2::new((screen_rect.center().x - cur_w * 0.5).max(0.0), 0.0),
            Vec2::new(cur_w.min(screen_rect.width()), cur_h.min(screen_rect.height())),
        );

        // Clip native OS Acrylic blur region to exact flat-top, bottom-rounded notch geometry
        let ppp = ctx.pixels_per_point();
        let clip_key = (
            (pill_rect.left() * ppp).round() as i32,
            (pill_rect.top() * ppp).round() as i32,
            (pill_rect.right() * ppp).round() as i32,
            (pill_rect.bottom() * ppp).round() as i32,
            (bottom_radius * ppp).round() as i32,
        );
        if self.last_clip_region != Some(clip_key) {
            apply_notch_clip_region(
                frame,
                clip_key.0,
                clip_key.1,
                clip_key.2,
                clip_key.3,
                clip_key.4,
            );
            self.last_clip_region = Some(clip_key);
        }

        let pointer_pos = ctx.input(|i| i.pointer.hover_pos());
        let pointer_in_pill = pointer_pos.is_some_and(|p| pill_rect.expand(8.0).contains(p));

        if pointer_in_pill {
            self.last_pointer_inside = now;
            self.hover_spring.set_target(1.0);
            if self.config.hover_to_expand && !self.is_expanded {
                self.is_expanded = true;
                self.position_window(ctx, true);
            }
        } else {
            self.hover_spring.set_target(0.0);
            if self.is_expanded
                && !self.is_pinned_open
                && !self.show_settings
                && now.duration_since(self.last_pointer_inside) > Duration::from_millis(380)
            {
                self.is_expanded = false;
            }
        }

        // Paint the Apple-style Frosted Glass surface + compact pill
        let bg_painter = ctx.layer_painter(egui::LayerId::background());
        draw_glass_surface(
            &bg_painter,
            pill_rect,
            bottom_radius,
            &palette,
            Some(&self.noise_tex),
            self.flash_strength,
            self.flash_rgb,
        );

        let compact_alpha = (1.0 - t * 2.4).clamp(0.0, 1.0);
        let live_count = self.matches.iter().filter(|m| m.status.is_active()).count();
        let time_secs = ctx.input(|i| i.time);

        if compact_alpha > 0.02 {
            let featured = self.current_featured_match();
            paint_compact_notch(
                &bg_painter,
                pill_rect,
                &palette,
                featured,
                live_count,
                time_secs,
                compact_alpha,
            );
        }

        // Handle clicks on the compact notch
        if t < 0.35 {
            Area::new(Id::new("notch_compact_click"))
                .order(Order::Foreground)
                .fixed_pos(pill_rect.min)
                .show(ctx, |ui| {
                    let resp = ui.allocate_response(pill_rect.size(), Sense::click());
                    if resp.clicked() {
                        self.is_expanded = true;
                        self.is_pinned_open = !self.config.hover_to_expand;
                        self.last_pointer_inside = now;
                        self.position_window(ctx, true);
                    }
                    if resp.secondary_clicked() {
                        self.cycle_match(1);
                    }
                });
        }

        // Render Expanded Frosted Glass Drawer when morphed open
        if t > 0.45 {
            let inner_rect = pill_rect.shrink2(Vec2::new(14.0, 12.0));
            let featured_clone = self.current_featured_match().cloned();
            let mut drawer_actions = None;

            Area::new(Id::new("notch_expanded_drawer"))
                .order(Order::Foreground)
                .fixed_pos(inner_rect.min)
                .show(ctx, |ui| {
                    ui.set_clip_rect(pill_rect.shrink(4.0));
                    ui.set_min_size(inner_rect.size());
                    ui.set_max_size(inner_rect.size());

                    drawer_actions = Some(render_expanded_drawer(
                        ui,
                        &palette,
                        &mut self.config,
                        &self.matches,
                        self.selected_sport,
                        featured_clone.as_ref(),
                        self.is_pinned_open,
                        self.show_settings,
                        &self.updated_at,
                        self.status_note.as_deref(),
                        self.is_demo_active,
                    ));
                });

            if let Some(act) = drawer_actions {
                if act.toggle_theme {
                    self.config.theme = self.config.theme.toggle();
                    self.theme_spring.set_target(self.config.theme.target_t());
                    self.config.save();
                }
                if act.toggle_demo_mode {
                    if !self.show_settings {
                        self.config.data_mode = match self.config.data_mode {
                            DataSourceMode::LiveApi => DataSourceMode::Demo,
                            DataSourceMode::Demo => DataSourceMode::LiveApi,
                        };
                    }
                    self.poller.send(PollerCommand::SetMode(self.config.data_mode));
                    self.config.save();
                }
                if act.refresh_now {
                    self.poller.send(PollerCommand::RefreshNow);
                }
                if act.toggle_pin_open {
                    self.is_pinned_open = !self.is_pinned_open;
                }
                if act.toggle_settings {
                    self.show_settings = !self.show_settings;
                }
                if let Some(filter) = act.select_filter {
                    self.selected_sport = filter;
                }
                if let Some(id) = act.select_match_id {
                    self.selected_match_id = Some(id);
                }
                if act.prev_match {
                    self.cycle_match(-1);
                }
                if act.next_match {
                    self.cycle_match(1);
                }
                if let Some(fav_id) = act.toggle_favorite_id {
                    if let Some(pos) = self.config.favorites.iter().position(|x| x == &fav_id) {
                        self.config.favorites.remove(pos);
                    } else {
                        self.config.favorites.push(fav_id);
                    }
                    self.config.save();
                }
                if act.config_changed {
                    self.theme_spring.set_target(self.config.theme.target_t());
                    self.poller
                        .send(PollerCommand::SetIntervalSecs(self.config.refresh_interval_secs));
                    self.config.save();
                }
                if act.sports_changed {
                    self.poller
                        .send(PollerCommand::SetEnabledSports(self.config.enabled_sports.clone()));
                }
                if act.quit_app {
                    self.poller.send(PollerCommand::Shutdown);
                    ctx.send_viewport_cmd(ViewportCommand::Close);
                }
            }
        }

        // Keep live pulse indicator & tray events smoothly responsive without wasting CPU
        if animating {
            ctx.request_repaint();
        } else if live_count > 0 || self.is_expanded {
            ctx.request_repaint_after(Duration::from_millis(60));
        } else {
            ctx.request_repaint_after(Duration::from_millis(180));
        }

        let _ = Align2::CENTER_CENTER;
    }
}
