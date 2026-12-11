use egui::{Color32, CornerRadius, Mesh, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, epaint::Vertex};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GlassThemeMode {
    Dark,
    Light,
}

impl GlassThemeMode {
    pub fn toggle(self) -> Self {
        match self {
            GlassThemeMode::Dark => GlassThemeMode::Light,
            GlassThemeMode::Light => GlassThemeMode::Dark,
        }
    }

    pub fn target_t(self) -> f32 {
        match self {
            GlassThemeMode::Dark => 0.0,
            GlassThemeMode::Light => 1.0,
        }
    }
}

/// Interpolated Frosted Glass color palette supporting smooth Dark <-> Light transitions.
#[derive(Debug, Clone, Copy)]
pub struct GlassPalette {
    pub surface_bg: Color32,
    pub card_bg: Color32,
    pub card_bg_hover: Color32,
    pub pill_bg: Color32,
    pub pill_active_bg: Color32,
    pub border_outer: Color32,
    pub border_inner_spec: Color32,
    pub sheen_top: Color32,
    pub shadow_color: Color32,
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub text_muted: Color32,
    pub divider: Color32,
    pub live_red: Color32,
    pub accent_blue: Color32,
    pub is_light: bool,
}

impl GlassPalette {
    /// `light_t`: 0.0 = Dark Frosted Glass, 1.0 = Light Frosted Glass.
    /// `opacity`: 0.60..=0.96 user-controlled glass opacity.
    pub fn from_lerp(light_t: f32, opacity: f32) -> Self {
        let t = light_t.clamp(0.0, 1.0);
        let op = opacity.clamp(0.55, 0.96);

        let dark_bg = Color32::from_rgba_unmultiplied(12, 15, 22, (255.0 * op) as u8);
        let light_bg = Color32::from_rgba_unmultiplied(244, 247, 253, (255.0 * (op + 0.04).min(0.96)) as u8);

        let dark_card = Color32::from_rgba_unmultiplied(255, 255, 255, 16);
        let light_card = Color32::from_rgba_unmultiplied(15, 23, 42, 12);

        let dark_card_hover = Color32::from_rgba_unmultiplied(255, 255, 255, 28);
        let light_card_hover = Color32::from_rgba_unmultiplied(15, 23, 42, 22);

        let dark_pill = Color32::from_rgba_unmultiplied(255, 255, 255, 14);
        let light_pill = Color32::from_rgba_unmultiplied(15, 23, 42, 12);

        let dark_pill_active = Color32::from_rgba_unmultiplied(255, 255, 255, 42);
        let light_pill_active = Color32::from_rgba_unmultiplied(15, 23, 42, 30);

        let dark_border_outer = Color32::from_rgba_unmultiplied(255, 255, 255, 38);
        let light_border_outer = Color32::from_rgba_unmultiplied(15, 23, 42, 34);

        let dark_border_spec = Color32::from_rgba_unmultiplied(255, 255, 255, 68);
        let light_border_spec = Color32::from_rgba_unmultiplied(255, 255, 255, 200);

        let dark_sheen = Color32::from_rgba_unmultiplied(255, 255, 255, 22);
        let light_sheen = Color32::from_rgba_unmultiplied(255, 255, 255, 110);

        let dark_shadow = Color32::from_rgba_unmultiplied(0, 0, 0, 95);
        let light_shadow = Color32::from_rgba_unmultiplied(15, 23, 42, 42);

        Self {
            surface_bg: lerp_color(dark_bg, light_bg, t),
            card_bg: lerp_color(dark_card, light_card, t),
            card_bg_hover: lerp_color(dark_card_hover, light_card_hover, t),
            pill_bg: lerp_color(dark_pill, light_pill, t),
            pill_active_bg: lerp_color(dark_pill_active, light_pill_active, t),
            border_outer: lerp_color(dark_border_outer, light_border_outer, t),
            border_inner_spec: lerp_color(dark_border_spec, light_border_spec, t),
            sheen_top: lerp_color(dark_sheen, light_sheen, t),
            shadow_color: lerp_color(dark_shadow, light_shadow, t),
            text_primary: lerp_color(
                Color32::from_rgb(248, 250, 252),
                Color32::from_rgb(15, 23, 42),
                t,
            ),
            text_secondary: lerp_color(
                Color32::from_rgb(186, 197, 214),
                Color32::from_rgb(51, 65, 85),
                t,
            ),
            text_muted: lerp_color(
                Color32::from_rgb(122, 134, 154),
                Color32::from_rgb(100, 116, 139),
                t,
            ),
            divider: lerp_color(
                Color32::from_rgba_unmultiplied(255, 255, 255, 20),
                Color32::from_rgba_unmultiplied(15, 23, 42, 18),
                t,
            ),
            live_red: Color32::from_rgb(244, 63, 94),
            accent_blue: lerp_color(
                Color32::from_rgb(96, 165, 250),
                Color32::from_rgb(37, 99, 235),
                t,
            ),
            is_light: t > 0.5,
        }
    }
}

pub fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let inv = 1.0 - t;
    Color32::from_rgba_unmultiplied(
        (a.r() as f32 * inv + b.r() as f32 * t).round() as u8,
        (a.g() as f32 * inv + b.g() as f32 * t).round() as u8,
        (a.b() as f32 * inv + b.b() as f32 * t).round() as u8,
        (a.a() as f32 * inv + b.a() as f32 * t).round() as u8,
    )
}

pub fn rgb_to_color(rgb: [u8; 3]) -> Color32 {
    Color32::from_rgb(rgb[0], rgb[1], rgb[2])
}

/// Renders a multi-layered Frosted Glass container with soft ambient shadow,
/// curved-glass top specular sheen, crisp specular rim, and optional score-flash aura.
pub fn draw_glass_surface(
    painter: &Painter,
    rect: Rect,
    rounding: f32,
    palette: &GlassPalette,
    flash_strength: f32,
    flash_rgb: [u8; 3],
) {
    let radius = rounding.min(rect.height() * 0.5).min(rect.width() * 0.5);
    let cr = CornerRadius::same(radius.round() as u8);

    // 1. Multi-layer soft ambient drop shadow
    for i in (1..=3).rev() {
        let spread = i as f32 * 3.0;
        let offset_y = i as f32 * 2.0;
        let alpha = (palette.shadow_color.a() as f32 / (i as f32 * 1.65)) as u8;
        let shadow_rect = rect.expand(spread).translate(egui::vec2(0.0, offset_y));
        let shadow_cr = CornerRadius::same((radius + spread).min(255.0) as u8);
        painter.rect_filled(
            shadow_rect,
            shadow_cr,
            Color32::from_rgba_unmultiplied(
                palette.shadow_color.r(),
                palette.shadow_color.g(),
                palette.shadow_color.b(),
                alpha,
            ),
        );
    }

    // 2. Optional score-change / goal glow aura
    if flash_strength > 0.01 {
        let glow_alpha = (flash_strength * 80.0).min(110.0) as u8;
        let glow_rect = rect.expand(4.0 * flash_strength);
        let glow_cr = CornerRadius::same((radius + 4.0).min(255.0) as u8);
        painter.rect_filled(
            glow_rect,
            glow_cr,
            Color32::from_rgba_unmultiplied(flash_rgb[0], flash_rgb[1], flash_rgb[2], glow_alpha),
        );
    }

    // 3. Base frosted translucent glass fill
    painter.rect_filled(rect, cr, palette.surface_bg);

    // 4. Top curved-glass specular highlight gradient (clipped to top 42% of surface)
    let sheen_rect = Rect::from_min_max(
        rect.min + egui::vec2(1.0, 1.0),
        Pos2::new(rect.max.x - 1.0, rect.min.y + rect.height() * 0.42),
    );
    if sheen_rect.height() > 2.0 && sheen_rect.width() > 2.0 {
        let clipped = painter.with_clip_rect(rect.shrink(1.0));
        let mut mesh = Mesh::default();
        let top_c = palette.sheen_top;
        let bot_c = Color32::TRANSPARENT;
        mesh.vertices.push(Vertex {
            pos: sheen_rect.left_top(),
            uv: Pos2::ZERO,
            color: top_c,
        });
        mesh.vertices.push(Vertex {
            pos: sheen_rect.right_top(),
            uv: Pos2::ZERO,
            color: top_c,
        });
        mesh.vertices.push(Vertex {
            pos: sheen_rect.right_bottom(),
            uv: Pos2::ZERO,
            color: bot_c,
        });
        mesh.vertices.push(Vertex {
            pos: sheen_rect.left_bottom(),
            uv: Pos2::ZERO,
            color: bot_c,
        });
        mesh.indices.extend_from_slice(&[0, 1, 2, 0, 2, 3]);
        clipped.add(Shape::mesh(mesh));
    }

    // 5. Inner specular rim (1px inset)
    let inner_rect = rect.shrink(1.0);
    let inner_cr = CornerRadius::same((radius - 1.0).max(0.0) as u8);
    painter.rect_stroke(
        inner_rect,
        inner_cr,
        Stroke::new(0.8_f32, palette.border_inner_spec),
        StrokeKind::Inside,
    );

    // 6. Crisp outer glass hairline border
    let border_color = if flash_strength > 0.05 {
        lerp_color(
            palette.border_outer,
            Color32::from_rgba_unmultiplied(flash_rgb[0], flash_rgb[1], flash_rgb[2], 210),
            flash_strength.clamp(0.0, 1.0),
        )
    } else {
        palette.border_outer
    };
    painter.rect_stroke(
        rect,
        cr,
        Stroke::new(1.0_f32, border_color),
        StrokeKind::Outside,
    );
}
