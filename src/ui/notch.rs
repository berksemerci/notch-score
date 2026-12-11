use egui::{Align2, Color32, CornerRadius, FontId, Painter, Pos2, Rect, Vec2};

use crate::sports::{MatchStatus, Sport, SportMatch};
use crate::ui::theme::{GlassPalette, rgb_to_color};

/// Renders the compact Dynamic Island / Notch pill content inside `rect`.
/// `alpha` fades content smoothly during expand/collapse transitions.
pub fn paint_compact_notch(
    painter: &Painter,
    rect: Rect,
    palette: &GlassPalette,
    current_match: Option<&SportMatch>,
    live_count: usize,
    time_secs: f64,
    alpha: f32,
) {
    if alpha <= 0.02 {
        return;
    }

    let fade = |c: Color32| -> Color32 {
        Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (c.a() as f32 * alpha) as u8)
    };

    let cy = rect.center().y;

    let Some(m) = current_match else {
        // Minimal idle notch state
        let pulse = ((time_secs * 2.5).sin() * 0.5 + 0.5) as f32;
        let dot_pos = Pos2::new(rect.left() + 18.0, cy);
        painter.circle_filled(
            dot_pos,
            3.5,
            fade(Color32::from_rgba_unmultiplied(
                96,
                165,
                250,
                (150.0 + pulse * 105.0) as u8,
            )),
        );
        painter.text(
            Pos2::new(rect.center().x + 4.0, cy),
            Align2::CENTER_CENTER,
            "NotchScore · Canlı skor bekleniyor",
            FontId::proportional(11.5),
            fade(palette.text_secondary),
        );
        return;
    };

    // Left live pulse indicator
    let left_x = rect.left() + 15.0;
    if m.status == MatchStatus::Live {
        let pulse = ((time_secs * 3.8).sin() * 0.5 + 0.5) as f32;
        painter.circle_filled(
            Pos2::new(left_x, cy),
            3.0 + pulse * 3.2,
            fade(Color32::from_rgba_unmultiplied(
                244,
                63,
                94,
                ((1.0 - pulse) * 90.0) as u8,
            )),
        );
        painter.circle_filled(Pos2::new(left_x, cy), 3.2, fade(palette.live_red));
    } else {
        let accent = rgb_to_color(m.sport.accent_rgb());
        painter.circle_filled(Pos2::new(left_x, cy), 3.0, fade(accent));
    }

    // Sport-specific compact layout
    match m.sport {
        Sport::Formula1 if !m.f1_standings.is_empty() => {
            paint_f1_compact(painter, rect, palette, m, fade);
        }
        Sport::Tennis => {
            paint_tennis_compact(painter, rect, palette, m, fade);
        }
        _ => {
            paint_versus_compact(painter, rect, palette, m, live_count, fade);
        }
    }
}

fn paint_versus_compact(
    painter: &Painter,
    rect: Rect,
    palette: &GlassPalette,
    m: &SportMatch,
    live_count: usize,
    fade: impl Fn(Color32) -> Color32,
) {
    let cy = rect.center().y;
    let cx = rect.center().x - 10.0;

    // Score capsule in center
    let score_text = if m.status == MatchStatus::Upcoming {
        "vs".to_string()
    } else {
        format!("{} - {}", m.home.score, m.away.score)
    };

    let score_galley = painter.layout_no_wrap(
        score_text,
        FontId::proportional(13.5),
        fade(palette.text_primary),
    );
    let score_w = score_galley.size().x;
    let pill_w = (score_w + 14.0).max(40.0);
    let score_rect = Rect::from_center_size(Pos2::new(cx, cy), Vec2::new(pill_w, 22.0));
    painter.rect_filled(score_rect, CornerRadius::same(11), fade(palette.pill_bg));
    painter.galley(
        Pos2::new(
            cx - score_galley.size().x * 0.5,
            cy - score_galley.size().y * 0.5,
        ),
        score_galley,
        Color32::TRANSPARENT,
    );

    // Home team (left of score)
    let home_x = score_rect.left() - 9.0;
    let home_galley = painter.layout_no_wrap(
        m.home.short_code.clone(),
        FontId::proportional(12.5),
        fade(palette.text_primary),
    );
    let home_w = home_galley.size().x;
    painter.galley(
        Pos2::new(home_x - home_w, cy - home_galley.size().y * 0.5),
        home_galley,
        Color32::TRANSPARENT,
    );
    painter.circle_filled(
        Pos2::new(home_x - home_w - 8.0, cy),
        3.5,
        fade(rgb_to_color(m.home.color_rgb)),
    );

    // Away team (right of score)
    let away_x = score_rect.right() + 9.0;
    let away_galley = painter.layout_no_wrap(
        m.away.short_code.clone(),
        FontId::proportional(12.5),
        fade(palette.text_primary),
    );
    let away_w = away_galley.size().x;
    painter.galley(
        Pos2::new(away_x, cy - away_galley.size().y * 0.5),
        away_galley,
        Color32::TRANSPARENT,
    );
    painter.circle_filled(
        Pos2::new(away_x + away_w + 8.0, cy),
        3.5,
        fade(rgb_to_color(m.away.color_rgb)),
    );

    // Right clock badge
    let clock_color = if m.status == MatchStatus::Live {
        rgb_to_color(m.sport.accent_rgb())
    } else {
        palette.text_muted
    };
    let clock_str = if m.clock_display.len() > 8 {
        m.clock_display.chars().take(8).collect()
    } else {
        m.clock_display.clone()
    };
    painter.text(
        Pos2::new(rect.right() - 14.0, cy),
        Align2::RIGHT_CENTER,
        clock_str,
        FontId::proportional(10.5),
        fade(clock_color),
    );

    // Subtle live count dot if multiple live matches exist
    if live_count > 1 {
        let badge_x = rect.left() + 28.0;
        painter.text(
            Pos2::new(badge_x, cy),
            Align2::LEFT_CENTER,
            format!("+{}", live_count - 1),
            FontId::proportional(9.5),
            fade(palette.text_muted),
        );
    }
}

fn paint_f1_compact(
    painter: &Painter,
    rect: Rect,
    palette: &GlassPalette,
    m: &SportMatch,
    fade: impl Fn(Color32) -> Color32,
) {
    let cy = rect.center().y;
    let mut x = rect.left() + 26.0;

    painter.text(
        Pos2::new(x, cy),
        Align2::LEFT_CENTER,
        "F1",
        FontId::proportional(11.5),
        fade(rgb_to_color(Sport::Formula1.accent_rgb())),
    );
    x += 22.0;

    for (idx, (pos, driver, rgb)) in m.f1_standings.iter().take(3).enumerate() {
        if idx > 0 {
            painter.text(
                Pos2::new(x, cy),
                Align2::LEFT_CENTER,
                "·",
                FontId::proportional(11.0),
                fade(palette.text_muted),
            );
            x += 9.0;
        }
        painter.circle_filled(Pos2::new(x + 2.5, cy), 2.5, fade(rgb_to_color(*rgb)));
        x += 8.0;
        let txt = format!("{} {}", pos, driver);
        let g = painter.layout_no_wrap(txt, FontId::proportional(11.0), fade(palette.text_primary));
        let w = g.size().x;
        painter.galley(Pos2::new(x, cy - g.size().y * 0.5), g, Color32::TRANSPARENT);
        x += w + 5.0;
    }

    painter.text(
        Pos2::new(rect.right() - 14.0, cy),
        Align2::RIGHT_CENTER,
        &m.clock_display,
        FontId::proportional(10.0),
        fade(palette.text_secondary),
    );
}

fn paint_tennis_compact(
    painter: &Painter,
    rect: Rect,
    palette: &GlassPalette,
    m: &SportMatch,
    fade: impl Fn(Color32) -> Color32,
) {
    let cy = rect.center().y;
    let text = format!(
        "{}  {} · {}  {}",
        m.home.short_code, m.home.score, m.away.score, m.away.short_code
    );
    painter.text(
        Pos2::new(rect.center().x - 10.0, cy),
        Align2::CENTER_CENTER,
        text,
        FontId::proportional(11.5),
        fade(palette.text_primary),
    );
    painter.text(
        Pos2::new(rect.right() - 14.0, cy),
        Align2::RIGHT_CENTER,
        &m.clock_display,
        FontId::proportional(10.0),
        fade(rgb_to_color(Sport::Tennis.accent_rgb())),
    );
}
