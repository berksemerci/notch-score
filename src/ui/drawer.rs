use egui::{
    Align, Color32, CornerRadius, FontId, Layout, RichText, ScrollArea, Sense, Stroke, StrokeKind,
    Ui, Vec2,
};

use crate::config::AppConfig;
use crate::sports::{DataSourceMode, MatchStatus, Sport, SportMatch};
use crate::ui::icons::{UiIcon, draw_icon};
use crate::ui::theme::{GlassPalette, GlassThemeMode, rgb_to_color};

/// Actions emitted by the Expanded Glass Card UI to the main app controller.
#[derive(Debug, Default)]
pub struct DrawerActions {
    pub toggle_theme: bool,
    pub toggle_demo_mode: bool,
    pub refresh_now: bool,
    pub toggle_pin_open: bool,
    pub toggle_settings: bool,
    pub select_filter: Option<Option<Sport>>,
    pub select_match_id: Option<String>,
    pub prev_match: bool,
    pub next_match: bool,
    pub toggle_favorite_id: Option<String>,
    pub config_changed: bool,
    pub sports_changed: bool,
    pub quit_app: bool,
}

#[allow(clippy::too_many_arguments)]
pub fn render_expanded_drawer(
    ui: &mut Ui,
    palette: &GlassPalette,
    config: &mut AppConfig,
    matches: &[SportMatch],
    selected_sport: Option<Sport>,
    featured_match: Option<&SportMatch>,
    is_pinned_open: bool,
    show_settings: bool,
    updated_at: &str,
    status_note: Option<&str>,
    is_demo: bool,
) -> DrawerActions {
    let mut actions = DrawerActions::default();

    // Header Bar
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;

        // Custom NotchScore vector brand mark + title
        draw_brand_mark(ui, palette);
        ui.label(
            RichText::new("NotchScore")
                .size(13.5)
                .strong()
                .color(palette.text_primary),
        );

        let mode_label = if is_demo { "DEMO" } else { "LIVE" };
        let mode_color = if is_demo {
            Color32::from_rgb(251, 191, 36)
        } else {
            Color32::from_rgb(52, 211, 153)
        };
        if glass_chip(ui, mode_label, true, mode_color, palette).clicked() {
            actions.toggle_demo_mode = true;
        }

        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 5.0;

            if glass_icon_btn(
                ui,
                if show_settings {
                    UiIcon::Close
                } else {
                    UiIcon::Sliders
                },
                show_settings,
                palette,
            )
            .on_hover_text("Settings")
            .clicked()
            {
                actions.toggle_settings = true;
            }

            if glass_icon_btn(
                ui,
                if is_pinned_open {
                    UiIcon::PinFilled
                } else {
                    UiIcon::Pin
                },
                is_pinned_open,
                palette,
            )
            .on_hover_text("Pin Open")
            .clicked()
            {
                actions.toggle_pin_open = true;
            }

            let theme_icon = match config.theme {
                GlassThemeMode::Dark => UiIcon::Sun,
                GlassThemeMode::Light => UiIcon::Moon,
            };
            if glass_icon_btn(ui, theme_icon, false, palette)
                .on_hover_text("Toggle Dark / Light Glass")
                .clicked()
            {
                actions.toggle_theme = true;
            }

            if glass_icon_btn(ui, UiIcon::Refresh, false, palette)
                .on_hover_text("Refresh Scores")
                .clicked()
            {
                actions.refresh_now = true;
            }
        });
    });

    ui.add_space(6.0);

    if show_settings {
        render_settings_panel(ui, palette, config, &mut actions);
        return actions;
    }

    // Sport Filter Pills
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 5.0;
        let all_active = selected_sport.is_none();
        if glass_filter_pill(ui, "All", all_active, palette.accent_blue, palette).clicked() {
            actions.select_filter = Some(None);
        }
        for sport in Sport::ALL {
            if !config.enabled_sports.contains(&sport) {
                continue;
            }
            let active = selected_sport == Some(sport);
            let accent = rgb_to_color(sport.accent_rgb());
            if glass_filter_pill(ui, sport.label(), active, accent, palette).clicked() {
                actions.select_filter = Some(Some(sport));
            }
        }
    });

    ui.add_space(8.0);

    // Featured Match Hero Card
    if let Some(m) = featured_match {
        render_featured_card(ui, palette, m, &config.favorites, &mut actions);
        ui.add_space(8.0);
    }

    // Scrollable Match List (only active ongoing events)
    let filtered: Vec<&SportMatch> = matches
        .iter()
        .filter(|m| m.status.is_active() && selected_sport.is_none_or(|s| m.sport == s))
        .collect();

    if filtered.is_empty() {
        ui.vertical_centered(|ui| {
            ui.add_space(18.0);
            ui.label(
                RichText::new("No active live events right now")
                    .size(12.0)
                    .color(palette.text_muted),
            );
            ui.add_space(18.0);
        });
    } else {
        ScrollArea::vertical()
            .max_height(155.0)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 4.0;
                for m in filtered {
                    let is_selected = featured_match.is_some_and(|f| f.id == m.id);
                    let is_fav = config.favorites.contains(&m.id);
                    render_match_row(ui, palette, m, is_selected, is_fav, &mut actions);
                }
            });
    }

    ui.add_space(4.0);

    // Subtle Footer Status
    ui.horizontal(|ui| {
        let note = status_note.unwrap_or("ESPN Live Scores");
        ui.label(RichText::new(note).size(10.0).color(palette.text_muted));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(
                RichText::new(format!("Updated {}", updated_at))
                    .size(10.0)
                    .color(palette.text_muted),
            );
        });
    });

    actions
}

fn render_featured_card(
    ui: &mut Ui,
    palette: &GlassPalette,
    m: &SportMatch,
    favorites: &[String],
    actions: &mut DrawerActions,
) {
    let accent = rgb_to_color(m.sport.accent_rgb());
    let is_fav = favorites.contains(&m.id);

    egui::Frame::NONE
        .fill(palette.card_bg)
        .corner_radius(CornerRadius::same(16))
        .stroke(Stroke::new(1.0_f32, palette.divider))
        .inner_margin(egui::Margin::symmetric(12, 10))
        .show(ui, |ui| {
            // Top league + status + prev/next controls
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(&m.league_name)
                        .size(11.0)
                        .strong()
                        .color(accent),
                );
                ui.label(RichText::new("·").size(11.0).color(palette.text_muted));
                let status_color = if m.status == MatchStatus::Live {
                    palette.live_red
                } else {
                    palette.text_secondary
                };
                ui.label(
                    RichText::new(&m.clock_display)
                        .size(11.0)
                        .strong()
                        .color(status_color),
                );

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    if glass_mini_btn(ui, UiIcon::ChevronRight, false, palette).clicked() {
                        actions.next_match = true;
                    }
                    if glass_mini_btn(ui, UiIcon::ChevronLeft, false, palette).clicked() {
                        actions.prev_match = true;
                    }
                    let star_icon = if is_fav {
                        UiIcon::StarFilled
                    } else {
                        UiIcon::Star
                    };
                    if glass_mini_btn(ui, star_icon, is_fav, palette).clicked() {
                        actions.toggle_favorite_id = Some(m.id.clone());
                    }
                });
            });

            ui.add_space(6.0);

            if m.sport == Sport::Formula1 && !m.f1_standings.is_empty() {
                // F1 Leaderboard Hero
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(8.0, 5.0);
                    for (pos, drv, rgb) in m.f1_standings.iter().take(5) {
                        egui::Frame::NONE
                            .fill(palette.pill_bg)
                            .corner_radius(CornerRadius::same(10))
                            .inner_margin(egui::Margin::symmetric(8, 4))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 4.0;
                                    ui.label(
                                        RichText::new(pos)
                                            .size(10.5)
                                            .strong()
                                            .color(rgb_to_color(*rgb)),
                                    );
                                    ui.label(
                                        RichText::new(drv)
                                            .size(11.5)
                                            .strong()
                                            .color(palette.text_primary),
                                    );
                                });
                            });
                    }
                });
            } else {
                // Head-to-Head Hero (Football / Basketball / Tennis)
                ui.columns(3, |cols| {
                    // Home
                    cols[0].vertical_centered(|ui| {
                        team_badge(ui, &m.home.short_code, m.home.color_rgb);
                        ui.add_space(3.0);
                        ui.label(
                            RichText::new(&m.home.name)
                                .size(11.5)
                                .strong()
                                .color(palette.text_primary),
                        );
                    });

                    // Center Score
                    cols[1].vertical_centered(|ui| {
                        ui.add_space(4.0);
                        let score_line = if m.status == MatchStatus::Upcoming {
                            "VS".to_string()
                        } else if m.sport == Sport::Tennis {
                            format!("{}\n{}", m.home.score, m.away.score)
                        } else {
                            format!("{} : {}", m.home.score, m.away.score)
                        };
                        let font_sz = if m.sport == Sport::Tennis { 14.0 } else { 24.0 };
                        ui.label(
                            RichText::new(score_line)
                                .size(font_sz)
                                .strong()
                                .color(palette.text_primary),
                        );
                    });

                    // Away
                    cols[2].vertical_centered(|ui| {
                        team_badge(ui, &m.away.short_code, m.away.color_rgb);
                        ui.add_space(3.0);
                        ui.label(
                            RichText::new(&m.away.name)
                                .size(11.5)
                                .strong()
                                .color(palette.text_primary),
                        );
                    });
                });
            }

            // Venue / Latest event
            if !m.detail_line.is_empty() || !m.events.is_empty() {
                ui.add_space(6.0);
                if let Some(ev) = m.events.first() {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(&ev.minute)
                                .size(10.0)
                                .strong()
                                .color(accent),
                        );
                        ui.label(
                            RichText::new(&ev.description)
                                .size(10.5)
                                .color(palette.text_secondary),
                        );
                    });
                } else if !m.detail_line.is_empty() {
                    ui.label(
                        RichText::new(&m.detail_line)
                            .size(10.0)
                            .color(palette.text_muted),
                    );
                }
            }
        });
}

fn render_match_row(
    ui: &mut Ui,
    palette: &GlassPalette,
    m: &SportMatch,
    is_selected: bool,
    is_fav: bool,
    actions: &mut DrawerActions,
) {
    let desired = Vec2::new(ui.available_width(), 34.0);
    let (rect, resp) = ui.allocate_exact_size(desired, Sense::click());

    let bg = if is_selected {
        palette.pill_active_bg
    } else if resp.hovered() {
        palette.card_bg_hover
    } else {
        palette.card_bg
    };

    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(11), bg);
    if is_selected {
        painter.rect_stroke(
            rect,
            CornerRadius::same(11),
            Stroke::new(1.0_f32, palette.border_outer),
            StrokeKind::Inside,
        );
    }

    let cy = rect.center().y;
    let accent = rgb_to_color(m.sport.accent_rgb());

    // Sport tag dot
    painter.circle_filled(
        egui::pos2(rect.left() + 11.0, cy),
        3.0,
        if m.status == MatchStatus::Live {
            palette.live_red
        } else {
            accent
        },
    );

    // Match title
    let title = if m.sport == Sport::Formula1 {
        format!("F1 · {}", m.league_name)
    } else {
        format!("{}  vs  {}", m.home.short_code, m.away.short_code)
    };
    painter.text(
        egui::pos2(rect.left() + 22.0, cy),
        egui::Align2::LEFT_CENTER,
        title,
        FontId::proportional(11.5),
        palette.text_primary,
    );

    // League muted tag
    if m.sport != Sport::Formula1 {
        painter.text(
            egui::pos2(rect.left() + 135.0, cy),
            egui::Align2::LEFT_CENTER,
            &m.league_name,
            FontId::proportional(10.0),
            palette.text_muted,
        );
    }

    // Right score & clock
    let right_score = if m.sport == Sport::Formula1 {
        m.f1_standings
            .first()
            .map(|(p, d, _)| format!("{} {}", p, d))
            .unwrap_or_default()
    } else if m.status == MatchStatus::Upcoming {
        m.clock_display.clone()
    } else {
        format!("{} - {}", m.home.score, m.away.score)
    };

    painter.text(
        egui::pos2(rect.right() - 78.0, cy),
        egui::Align2::RIGHT_CENTER,
        right_score,
        FontId::proportional(12.0),
        palette.text_primary,
    );

    let clock_txt = if m.status == MatchStatus::Upcoming {
        ""
    } else {
        &m.clock_display
    };
    if !clock_txt.is_empty() {
        painter.text(
            egui::pos2(rect.right() - 10.0, cy),
            egui::Align2::RIGHT_CENTER,
            clock_txt,
            FontId::proportional(10.0),
            if m.status == MatchStatus::Live {
                accent
            } else {
                palette.text_muted
            },
        );
    } else if is_fav {
        draw_icon(
            painter,
            egui::pos2(rect.right() - 14.0, cy),
            10.0,
            UiIcon::StarFilled,
            Color32::from_rgb(251, 191, 36),
        );
    }

    if resp.clicked() {
        actions.select_match_id = Some(m.id.clone());
    }
}

fn render_settings_panel(
    ui: &mut Ui,
    palette: &GlassPalette,
    config: &mut AppConfig,
    actions: &mut DrawerActions,
) {
    ScrollArea::vertical()
        .max_height(335.0)
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 8.0;

            // Theme Mode
            setting_card(ui, palette, "Glass Theme", |ui| {
                ui.horizontal(|ui| {
                    if glass_filter_pill(
                        ui,
                        "Dark Glass",
                        config.theme == GlassThemeMode::Dark,
                        palette.accent_blue,
                        palette,
                    )
                    .clicked()
                    {
                        config.theme = GlassThemeMode::Dark;
                        actions.config_changed = true;
                    }
                    if glass_filter_pill(
                        ui,
                        "Light Glass",
                        config.theme == GlassThemeMode::Light,
                        palette.accent_blue,
                        palette,
                    )
                    .clicked()
                    {
                        config.theme = GlassThemeMode::Light;
                        actions.config_changed = true;
                    }
                });

                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Glass Opacity")
                            .size(11.0)
                            .color(palette.text_secondary),
                    );
                    if ui
                        .add(egui::Slider::new(&mut config.glass_opacity, 0.38..=0.90).show_value(false))
                        .changed()
                    {
                        actions.config_changed = true;
                    }
                    ui.label(
                        RichText::new(format!("{}%", (config.glass_opacity * 100.0).round() as i32))
                            .size(10.5)
                            .color(palette.text_muted),
                    );
                });
            });

            // Notch Behavior
            setting_card(ui, palette, "Notch Behavior", |ui| {
                if ui
                    .checkbox(&mut config.hover_to_expand, "Auto-expand on hover")
                    .changed()
                {
                    actions.config_changed = true;
                }

                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Top Margin")
                            .size(11.0)
                            .color(palette.text_secondary),
                    );
                    if ui
                        .add(egui::Slider::new(&mut config.top_margin_px, 0.0..=24.0).show_value(false))
                        .changed()
                    {
                        actions.config_changed = true;
                    }
                    ui.label(
                        RichText::new(format!("{}px", config.top_margin_px.round() as i32))
                            .size(10.5)
                            .color(palette.text_muted),
                    );
                });

                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Auto-cycle Live")
                            .size(11.0)
                            .color(palette.text_secondary),
                    );
                    for (label, secs) in [("Off", 0u64), ("12s", 12), ("25s", 25)] {
                        if glass_filter_pill(
                            ui,
                            label,
                            config.auto_cycle_secs == secs,
                            palette.accent_blue,
                            palette,
                        )
                        .clicked()
                        {
                            config.auto_cycle_secs = secs;
                            actions.config_changed = true;
                        }
                    }
                });
            });

            // Sports & Data Source
            setting_card(ui, palette, "Sports & Data Source", |ui| {
                ui.horizontal_wrapped(|ui| {
                    for sport in Sport::ALL {
                        let mut enabled = config.enabled_sports.contains(&sport);
                        if ui.checkbox(&mut enabled, sport.label()).changed() {
                            if enabled {
                                if !config.enabled_sports.contains(&sport) {
                                    config.enabled_sports.push(sport);
                                }
                            } else if config.enabled_sports.len() > 1 {
                                config.enabled_sports.retain(|s| *s != sport);
                            }
                            actions.config_changed = true;
                            actions.sports_changed = true;
                        }
                    }
                });

                ui.horizontal(|ui| {
                    if glass_filter_pill(
                        ui,
                        "Live API (Free)",
                        config.data_mode == DataSourceMode::LiveApi,
                        Color32::from_rgb(52, 211, 153),
                        palette,
                    )
                    .clicked()
                    {
                        config.data_mode = DataSourceMode::LiveApi;
                        actions.toggle_demo_mode = true;
                    }
                    if glass_filter_pill(
                        ui,
                        "Demo Simulation",
                        config.data_mode == DataSourceMode::Demo,
                        Color32::from_rgb(251, 191, 36),
                        palette,
                    )
                    .clicked()
                    {
                        config.data_mode = DataSourceMode::Demo;
                        actions.toggle_demo_mode = true;
                    }
                });
            });

            // Quit Button
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("NotchScore v0.1.0 · MIT Open Source")
                        .size(10.0)
                        .color(palette.text_muted),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if glass_chip(ui, "Quit App", true, palette.live_red, palette).clicked()
                    {
                        actions.quit_app = true;
                    }
                });
            });
        });
}

fn setting_card(ui: &mut Ui, palette: &GlassPalette, title: &str, body: impl FnOnce(&mut Ui)) {
    egui::Frame::NONE
        .fill(palette.card_bg)
        .corner_radius(CornerRadius::same(14))
        .stroke(Stroke::new(1.0_f32, palette.divider))
        .inner_margin(egui::Margin::symmetric(12, 9))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new(title)
                    .size(11.0)
                    .strong()
                    .color(palette.text_primary),
            );
            ui.add_space(4.0);
            body(ui);
        });
}

fn draw_brand_mark(ui: &mut Ui, palette: &GlassPalette) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(22.0, 14.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(7), palette.pill_active_bg);
    p.rect_stroke(
        rect,
        CornerRadius::same(7),
        Stroke::new(0.9_f32, palette.border_outer),
        StrokeKind::Inside,
    );
    // Live coral dot on the left
    p.circle_filled(
        egui::pos2(rect.left() + 5.5, rect.center().y),
        2.3,
        palette.live_red,
    );
    // Minimal score dash bars on the right
    let bar_y = rect.center().y;
    p.line_segment(
        [egui::pos2(rect.left() + 10.5, bar_y), egui::pos2(rect.left() + 14.0, bar_y)],
        Stroke::new(1.6_f32, palette.text_primary),
    );
    p.circle_filled(
        egui::pos2(rect.right() - 4.5, bar_y),
        1.6,
        Color32::from_rgb(52, 211, 153),
    );
}

fn team_badge(ui: &mut Ui, code: &str, rgb: [u8; 3]) {
    let size = Vec2::splat(36.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let painter = ui.painter();
    let fill = Color32::from_rgba_unmultiplied(rgb[0], rgb[1], rgb[2], 78);
    let stroke = Color32::from_rgba_unmultiplied(rgb[0], rgb[1], rgb[2], 200);
    painter.circle_filled(rect.center(), 17.0, fill);
    painter.circle_stroke(rect.center(), 17.0, Stroke::new(1.2_f32, stroke));
    // Crisp high-contrast text (dark on very bright yellow/white badges, pure white otherwise)
    let luminance = 0.299 * rgb[0] as f32 + 0.587 * rgb[1] as f32 + 0.114 * rgb[2] as f32;
    let text_color = if luminance > 195.0 {
        Color32::from_rgb(15, 23, 42)
    } else {
        Color32::from_rgb(248, 250, 252)
    };
    painter.text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        code,
        FontId::proportional(11.0),
        text_color,
    );
}

fn glass_icon_btn(
    ui: &mut Ui,
    icon: UiIcon,
    active: bool,
    palette: &GlassPalette,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(26.0), Sense::click());
    let bg = if active {
        palette.pill_active_bg
    } else if resp.hovered() {
        palette.card_bg_hover
    } else {
        palette.pill_bg
    };
    let p = ui.painter();
    p.circle_filled(rect.center(), 12.5, bg);
    if active || resp.hovered() {
        p.circle_stroke(rect.center(), 12.5, Stroke::new(0.8_f32, palette.divider));
    }
    let icon_color = if active {
        palette.accent_blue
    } else {
        palette.text_primary
    };
    draw_icon(p, rect.center(), 12.0, icon, icon_color);
    resp
}

fn glass_mini_btn(
    ui: &mut Ui,
    icon: UiIcon,
    highlighted: bool,
    palette: &GlassPalette,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(22.0), Sense::click());
    let p = ui.painter();
    if resp.hovered() {
        p.circle_filled(rect.center(), 10.5, palette.card_bg_hover);
    }
    let color = if highlighted {
        Color32::from_rgb(251, 191, 36)
    } else {
        palette.text_secondary
    };
    draw_icon(p, rect.center(), 11.0, icon, color);
    resp
}

fn glass_chip(
    ui: &mut Ui,
    label: &str,
    tinted: bool,
    accent: Color32,
    palette: &GlassPalette,
) -> egui::Response {
    let galley = ui.painter().layout_no_wrap(
        label.to_string(),
        FontId::proportional(10.0),
        if tinted { accent } else { palette.text_secondary },
    );
    let size = Vec2::new(galley.size().x + 14.0, 20.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let bg = if tinted {
        Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), if resp.hovered() { 48 } else { 32 })
    } else if resp.hovered() {
        palette.card_bg_hover
    } else {
        palette.pill_bg
    };
    ui.painter().rect_filled(rect, CornerRadius::same(10), bg);
    ui.painter().galley(
        rect.center() - galley.size() * 0.5,
        galley,
        Color32::TRANSPARENT,
    );
    resp
}

fn glass_filter_pill(
    ui: &mut Ui,
    label: &str,
    active: bool,
    accent: Color32,
    palette: &GlassPalette,
) -> egui::Response {
    let text_color = if active {
        palette.text_primary
    } else {
        palette.text_secondary
    };
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), FontId::proportional(11.0), text_color);
    let size = Vec2::new(galley.size().x + 16.0, 24.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let bg = if active {
        Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 52)
    } else if resp.hovered() {
        palette.card_bg_hover
    } else {
        palette.pill_bg
    };
    ui.painter().rect_filled(rect, CornerRadius::same(12), bg);
    if active {
        ui.painter().rect_stroke(
            rect,
            CornerRadius::same(12),
            Stroke::new(
                1.0_f32,
                Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 145),
            ),
            StrokeKind::Inside,
        );
    }
    ui.painter().galley(
        rect.center() - galley.size() * 0.5,
        galley,
        Color32::TRANSPARENT,
    );
    resp
}
