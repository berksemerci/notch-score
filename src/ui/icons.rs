use std::f32::consts::{FRAC_PI_4, PI, TAU};

use egui::{Color32, Painter, Pos2, Shape, Stroke, pos2};

/// Crisp, Apple SF Symbols-style geometric vector icons painted at any DPI with zero font fallback issues.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiIcon {
    Sun,
    Moon,
    Refresh,
    Pin,
    PinFilled,
    Sliders,
    Close,
    ChevronLeft,
    ChevronRight,
    Star,
    StarFilled,
}

pub fn draw_icon(painter: &Painter, center: Pos2, size: f32, icon: UiIcon, color: Color32) {
    let r = size * 0.5;
    let stroke = Stroke::new((size * 0.115).clamp(1.15, 1.6), color);

    match icon {
        UiIcon::Sun => {
            let core_r = r * 0.42;
            painter.circle_stroke(center, core_r, stroke);
            let inner = r * 0.68;
            let outer = r * 0.96;
            for i in 0..8 {
                let a = (i as f32) * FRAC_PI_4;
                let p1 = pos2(center.x + a.cos() * inner, center.y + a.sin() * inner);
                let p2 = pos2(center.x + a.cos() * outer, center.y + a.sin() * outer);
                painter.line_segment([p1, p2], stroke);
            }
        }
        UiIcon::Moon => {
            // Crisp crescent moon drawn as an outer arc + inner offset cutout arc
            let steps = 18usize;
            let outer_r = r * 0.84;
            let start = -0.35 * PI;
            let end = 0.85 * PI;
            let mut pts = Vec::with_capacity(steps + 1);
            for i in 0..=steps {
                let t = i as f32 / steps as f32;
                let a = start + t * (end - start);
                pts.push(pos2(center.x + a.cos() * outer_r, center.y + a.sin() * outer_r));
            }
            // Inner curve returning back to start
            let c2 = pos2(center.x + r * 0.34, center.y - r * 0.28);
            let inner_r = r * 0.64;
            let in_start = 0.62 * PI;
            let in_end = -0.18 * PI;
            for i in 0..=steps {
                let t = i as f32 / steps as f32;
                let a = in_start + t * (in_end - in_start);
                pts.push(pos2(c2.x + a.cos() * inner_r, c2.y + a.sin() * inner_r));
            }
            painter.add(Shape::closed_line(pts, stroke));
        }
        UiIcon::Refresh => {
            // 270-degree circular arc + sleek arrow head
            let arc_r = r * 0.76;
            let steps = 20usize;
            let start = -0.25 * PI;
            let end = 1.35 * PI;
            let mut pts = Vec::with_capacity(steps + 1);
            for i in 0..=steps {
                let t = i as f32 / steps as f32;
                let a = start + t * (end - start);
                pts.push(pos2(center.x + a.cos() * arc_r, center.y + a.sin() * arc_r));
            }
            painter.add(Shape::line(pts, stroke));

            // Arrowhead at start of arc (top-right)
            let tip = pos2(
                center.x + start.cos() * arc_r,
                center.y + start.sin() * arc_r,
            );
            let arm = r * 0.36;
            painter.line_segment([tip, pos2(tip.x - arm, tip.y - arm * 0.1)], stroke);
            painter.line_segment([tip, pos2(tip.x + arm * 0.1, tip.y - arm)], stroke);
        }
        UiIcon::Pin | UiIcon::PinFilled => {
            let filled = matches!(icon, UiIcon::PinFilled);
            // Crisp vertical SF Symbols-style pushpin: flat top cap, tapered neck, base flange, needle
            let top_y = center.y - r * 0.72;
            let flange_y = center.y + r * 0.16;
            let tip_y = center.y + r * 0.82;

            let body = vec![
                pos2(center.x - r * 0.44, top_y),
                pos2(center.x + r * 0.44, top_y),
                pos2(center.x + r * 0.28, top_y + r * 0.34),
                pos2(center.x + r * 0.56, flange_y),
                pos2(center.x - r * 0.56, flange_y),
                pos2(center.x - r * 0.28, top_y + r * 0.34),
            ];
            if filled {
                painter.add(Shape::convex_polygon(body.clone(), color, Stroke::NONE));
                painter.add(Shape::closed_line(body, Stroke::new(0.8_f32, color)));
            } else {
                painter.add(Shape::closed_line(body, stroke));
            }
            // Pin needle
            painter.line_segment(
                [pos2(center.x, flange_y), pos2(center.x, tip_y)],
                stroke,
            );
        }
        UiIcon::Sliders => {
            // Modern Apple Control Center style 3 horizontal slider lines with knobs
            let y_top = center.y - r * 0.52;
            let y_mid = center.y;
            let y_bot = center.y + r * 0.52;
            let x_l = center.x - r * 0.78;
            let x_r = center.x + r * 0.78;
            let knob_r = r * 0.19;

            let k1 = center.x - r * 0.22;
            let k2 = center.x + r * 0.26;
            let k3 = center.x - r * 0.10;

            for (y, kx) in [(y_top, k1), (y_mid, k2), (y_bot, k3)] {
                painter.line_segment([pos2(x_l, y), pos2(kx - knob_r, y)], stroke);
                painter.line_segment([pos2(kx + knob_r, y), pos2(x_r, y)], stroke);
                painter.circle_filled(pos2(kx, y), knob_r, color);
            }
        }
        UiIcon::Close => {
            let d = r * 0.58;
            painter.line_segment(
                [pos2(center.x - d, center.y - d), pos2(center.x + d, center.y + d)],
                stroke,
            );
            painter.line_segment(
                [pos2(center.x + d, center.y - d), pos2(center.x - d, center.y + d)],
                stroke,
            );
        }
        UiIcon::ChevronLeft => {
            let dx = r * 0.32;
            let dy = r * 0.58;
            painter.add(Shape::line(
                vec![
                    pos2(center.x + dx, center.y - dy),
                    pos2(center.x - dx, center.y),
                    pos2(center.x + dx, center.y + dy),
                ],
                stroke,
            ));
        }
        UiIcon::ChevronRight => {
            let dx = r * 0.32;
            let dy = r * 0.58;
            painter.add(Shape::line(
                vec![
                    pos2(center.x - dx, center.y - dy),
                    pos2(center.x + dx, center.y),
                    pos2(center.x - dx, center.y + dy),
                ],
                stroke,
            ));
        }
        UiIcon::Star | UiIcon::StarFilled => {
            let outer_r = r * 0.85;
            let inner_r = r * 0.38;
            let mut pts = Vec::with_capacity(10);
            for i in 0..10 {
                let rad = if i % 2 == 0 { outer_r } else { inner_r };
                let a = -PI * 0.5 + (i as f32) * (TAU / 10.0);
                pts.push(pos2(center.x + a.cos() * rad, center.y + a.sin() * rad));
            }
            if matches!(icon, UiIcon::StarFilled) {
                painter.add(Shape::convex_polygon(pts.clone(), color, Stroke::NONE));
                painter.add(Shape::closed_line(pts, Stroke::new(0.8_f32, color)));
            } else {
                painter.add(Shape::closed_line(pts, stroke));
            }
        }
    }
}
