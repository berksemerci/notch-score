use egui::{
    Color32, ColorImage, Context, CornerRadius, Painter, Pos2, Rect, Shape, Stroke, TextureHandle,
    TextureOptions, pos2,
};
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

/// Interpolated Apple-style Frosted Glass palette supporting smooth Dark <-> Light transitions.
#[derive(Debug, Clone, Copy)]
pub struct GlassPalette {
    pub surface_bg: Color32,
    pub surface_frost_tint: Color32,
    pub card_bg: Color32,
    pub card_bg_hover: Color32,
    pub pill_bg: Color32,
    pub pill_active_bg: Color32,
    pub border_outer: Color32,
    pub border_inner_spec: Color32,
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
    /// `opacity`: 0.40..=0.90 user-controlled frosted glass density.
    pub fn from_lerp(light_t: f32, opacity: f32) -> Self {
        let t = light_t.clamp(0.0, 1.0);
        let op = opacity.clamp(0.38, 0.92);

        // Airy Apple-style translucent obsidian & frosted snow tints (paired with OS Acrylic blur)
        let dark_bg = Color32::from_rgba_unmultiplied(16, 19, 28, (255.0 * op) as u8);
        let light_bg = Color32::from_rgba_unmultiplied(245, 248, 255, (255.0 * (op + 0.06).min(0.92)) as u8);

        // Subtle satin frost veil
        let dark_frost = Color32::from_rgba_unmultiplied(210, 224, 255, 11);
        let light_frost = Color32::from_rgba_unmultiplied(255, 255, 255, 42);

        let dark_card = Color32::from_rgba_unmultiplied(255, 255, 255, 16);
        let light_card = Color32::from_rgba_unmultiplied(255, 255, 255, 92);

        let dark_card_hover = Color32::from_rgba_unmultiplied(255, 255, 255, 28);
        let light_card_hover = Color32::from_rgba_unmultiplied(255, 255, 255, 138);

        let dark_pill = Color32::from_rgba_unmultiplied(255, 255, 255, 18);
        let light_pill = Color32::from_rgba_unmultiplied(15, 23, 42, 14);

        let dark_pill_active = Color32::from_rgba_unmultiplied(255, 255, 255, 38);
        let light_pill_active = Color32::from_rgba_unmultiplied(15, 23, 42, 26);

        let dark_border_outer = Color32::from_rgba_unmultiplied(255, 255, 255, 52);
        let light_border_outer = Color32::from_rgba_unmultiplied(15, 23, 42, 34);

        let dark_border_spec = Color32::from_rgba_unmultiplied(255, 255, 255, 32);
        let light_border_spec = Color32::from_rgba_unmultiplied(255, 255, 255, 180);

        Self {
            surface_bg: lerp_color(dark_bg, light_bg, t),
            surface_frost_tint: lerp_color(dark_frost, light_frost, t),
            card_bg: lerp_color(dark_card, light_card, t),
            card_bg_hover: lerp_color(dark_card_hover, light_card_hover, t),
            pill_bg: lerp_color(dark_pill, light_pill, t),
            pill_active_bg: lerp_color(dark_pill_active, light_pill_active, t),
            border_outer: lerp_color(dark_border_outer, light_border_outer, t),
            border_inner_spec: lerp_color(dark_border_spec, light_border_spec, t),
            text_primary: lerp_color(
                Color32::from_rgb(248, 250, 252),
                Color32::from_rgb(15, 23, 42),
                t,
            ),
            text_secondary: lerp_color(
                Color32::from_rgb(196, 206, 224),
                Color32::from_rgb(51, 65, 85),
                t,
            ),
            text_muted: lerp_color(
                Color32::from_rgb(132, 145, 168),
                Color32::from_rgb(100, 116, 139),
                t,
            ),
            divider: lerp_color(
                Color32::from_rgba_unmultiplied(255, 255, 255, 24),
                Color32::from_rgba_unmultiplied(15, 23, 42, 20),
                t,
            ),
            live_red: Color32::from_rgb(255, 69, 88),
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

/// Generates a subtle, tileable 64x64 monochrome satin-frost grain texture for Apple-style frosted glass.
pub fn create_frosted_noise_texture(ctx: &Context) -> TextureHandle {
    let size = 64usize;
    let mut pixels = Vec::with_capacity(size * size);
    let mut state: u32 = 0xA3C5_912B;
    for _ in 0..(size * size) {
        // Fast xorshift32 PRNG for fine frosted grain
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        let v = ((state & 0xFF) as u8).saturating_add(160);
        let alpha = ((state >> 8) & 0x0F) as u8; // Subtle 0..15 alpha micro-grain
        pixels.push(Color32::from_rgba_unmultiplied(v, v, v, alpha));
    }
    let image = ColorImage {
        size: [size, size],
        pixels,
    };
    ctx.load_texture("frosted_glass_grain", image, TextureOptions::LINEAR_REPEAT)
}

/// Flat-top, smoothly bottom-rounded corner radius for a flush top-bezel notch.
pub fn notch_corner_radius(bottom_radius: f32) -> CornerRadius {
    let r = bottom_radius.clamp(0.0, 255.0).round() as u8;
    CornerRadius {
        nw: 0,
        ne: 0,
        sw: r,
        se: r,
    }
}

/// Renders an Apple-style Frosted Glass notch surface:
/// - Completely flat top edge (y = 0) fused seamlessly to the screen top bezel
/// - Smoothly rounded bottom-left & bottom-right corners (zero square corner bleed)
/// - Translucent satin frost fill + subtle micro-grain texture + crisp U-shaped specular glass rim
pub fn draw_glass_surface(
    painter: &Painter,
    rect: Rect,
    bottom_radius: f32,
    palette: &GlassPalette,
    noise_tex: Option<&TextureHandle>,
    flash_strength: f32,
    flash_rgb: [u8; 3],
) {
    let r = bottom_radius.min(rect.height()).min(rect.width() * 0.5);
    let cr = notch_corner_radius(r);

    // 1. Base frosted translucent fill
    painter.rect_filled(rect, cr, palette.surface_bg);

    // 2. Subtle satin frost veil inside the exact rounded notch shape
    painter.rect_filled(rect, cr, palette.surface_frost_tint);

    // 3. Optional score-change luminous tint inside the notch
    if flash_strength > 0.01 {
        let a = (flash_strength * 46.0).min(64.0) as u8;
        painter.rect_filled(
            rect,
            cr,
            Color32::from_rgba_unmultiplied(flash_rgb[0], flash_rgb[1], flash_rgb[2], a),
        );
    }

    // 4. Fine frosted-glass micro-grain texture (strictly inside the notch)
    if let Some(tex) = noise_tex {
        let uv = Rect::from_min_max(
            Pos2::ZERO,
            pos2(rect.width() / 64.0, rect.height() / 64.0),
        );
        let tint = if palette.is_light {
            Color32::from_rgba_unmultiplied(255, 255, 255, 190)
        } else {
            Color32::from_rgba_unmultiplied(220, 232, 255, 150)
        };
        painter.image(tex.id(), rect, uv, tint);
    }

    // 5. Crisp U-shaped glass rim along left, bottom-left arc, bottom, bottom-right arc, and right
    //    (Open at the top so the flat top edge fuses cleanly into the top screen bezel!)
    let border_color = if flash_strength > 0.05 {
        lerp_color(
            palette.border_outer,
            Color32::from_rgba_unmultiplied(flash_rgb[0], flash_rgb[1], flash_rgb[2], 220),
            flash_strength.clamp(0.0, 1.0),
        )
    } else {
        palette.border_outer
    };

    // Inner subtle specular rim (inset 1.2px)
    draw_u_notch_stroke(
        painter,
        Rect::from_min_max(
            pos2(rect.left() + 1.5, rect.top()),
            pos2(rect.right() - 1.5, rect.bottom() - 1.5),
        ),
        (r - 1.5).max(1.0),
        Stroke::new(0.8_f32, palette.border_inner_spec),
    );

    // Outer crisp glass hairline rim (inset 0.5px so it never clips outside the window region)
    draw_u_notch_stroke(
        painter,
        Rect::from_min_max(
            pos2(rect.left() + 0.5, rect.top()),
            pos2(rect.right() - 0.5, rect.bottom() - 0.5),
        ),
        (r - 0.5).max(1.0),
        Stroke::new(1.0_f32, border_color),
    );
}

/// Draws a smooth anti-aliased U-shaped path (left edge -> bottom-left arc -> bottom -> bottom-right arc -> right edge).
fn draw_u_notch_stroke(painter: &Painter, rect: Rect, r: f32, stroke: Stroke) {
    let steps = 16usize;
    let mut pts = Vec::with_capacity(steps * 2 + 4);

    // Top-left down to start of bottom-left arc
    pts.push(pos2(rect.left(), rect.top()));

    // Bottom-left arc: center (left + r, bottom - r), angle PI -> PI/2
    let bl_cx = rect.left() + r;
    let bl_cy = rect.bottom() - r;
    for i in 0..=steps {
        let angle = std::f32::consts::PI - (i as f32 / steps as f32) * std::f32::consts::FRAC_PI_2;
        pts.push(pos2(bl_cx + r * angle.cos(), bl_cy + r * angle.sin()));
    }

    // Bottom-right arc: center (right - r, bottom - r), angle PI/2 -> 0
    let br_cx = rect.right() - r;
    let br_cy = rect.bottom() - r;
    for i in 0..=steps {
        let angle = std::f32::consts::FRAC_PI_2 - (i as f32 / steps as f32) * std::f32::consts::FRAC_PI_2;
        pts.push(pos2(br_cx + r * angle.cos(), br_cy + r * angle.sin()));
    }

    // Up to top-right
    pts.push(pos2(rect.right(), rect.top()));

    painter.add(Shape::line(pts, stroke));
}
