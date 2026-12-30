use gpui::{App, Hsla, IntoElement, Pixels, px, rgb};

pub use gpui_material::*;
pub use gpui_material::theme::ColorRole;
use gpui_material::theme::{Appearance, Argb, ColorScheme, MotionScheme};

pub fn color(dark: bool, role: ColorRole) -> Hsla {
    from_argb(ColorScheme::baseline(if dark { Appearance::Dark } else { Appearance::Light }).color(role))
}

pub fn baseline(dark: bool) -> MaterialTheme {
    MaterialTheme::baseline(if dark { Appearance::Dark } else { Appearance::Light }).motion(MotionScheme::Expressive)
}

pub fn alpha(color: Hsla, alpha: f32) -> Hsla {
    Hsla { a: alpha.clamp(0.0, 1.0), ..color }
}

fn from_argb(color: Argb) -> Hsla {
    let [a, r, g, b] = color.channels();
    let mut result: Hsla = rgb((u32::from(r) << 16) | (u32::from(g) << 8) | u32::from(b)).into();
    result.a = f32::from(a) / 255.0;
    result
}

pub fn to_argb(color: Hsla) -> Argb {
    let color = color.to_rgb();
    let channel = |value: f32| (value.clamp(0.0, 1.0) * 255.0).round() as u8;
    Argb::from_rgba(channel(color.r), channel(color.g), channel(color.b), channel(color.a))
}

pub fn theme_from_ui(theme: &crate::theme::Theme) -> MaterialTheme {
    let mut material = baseline(theme.dark);
    let opaque = |color: Hsla| Hsla { a: 1.0, ..color };
    material.colors.set_color(ColorRole::Primary, to_argb(opaque(theme.accent)));
    material.colors.set_color(ColorRole::OnPrimary, to_argb(if theme.accent.l > 0.55 { gpui::black() } else { gpui::white() }));
    material.colors.set_color(ColorRole::SurfaceContainerHigh, to_argb(opaque(theme.card)));
    material.colors.set_color(ColorRole::SurfaceContainerHighest, to_argb(opaque(theme.card)));
    material.colors.set_color(ColorRole::OnSurface, to_argb(opaque(theme.text)));
    material.colors.set_color(ColorRole::OnSurfaceVariant, to_argb(opaque(theme.text_secondary)));
    material.colors.set_color(ColorRole::Outline, to_argb(opaque(theme.border)));
    material.colors.set_color(ColorRole::OutlineVariant, to_argb(opaque(theme.border)));
    material
}

pub fn sync(theme: &crate::theme::Theme, cx: &mut App) {
    gpui_material::set_material_theme(theme_from_ui(theme), cx);
}

pub fn scoped(child: impl IntoElement, theme: &crate::theme::Theme) -> ThemeScope {
    ThemeScope::new(child).theme(theme_from_ui(theme))
}

pub mod shape {
    use super::Pixels;
    use super::px;

    pub const EXTRA_SMALL: Pixels = px(4.0);
    pub const SMALL: Pixels = px(8.0);
    pub const MEDIUM: Pixels = px(12.0);
    pub const LARGE: Pixels = px(16.0);
    pub const EXTRA_LARGE: Pixels = px(28.0);
    pub const FULL: Pixels = px(9999.0);
}

pub mod motion {
    use std::time::Duration;

    pub const FAST: Duration = Duration::from_millis(100);
    pub const STANDARD: Duration = Duration::from_millis(250);
    pub const EMPHASIZED: Duration = Duration::from_millis(400);
    pub const SPATIAL_DAMPING: f32 = 0.8;
    pub const SPATIAL_STIFFNESS: f32 = 380.0;
    pub const EFFECTS_DAMPING: f32 = 1.0;
    pub const EFFECTS_STIFFNESS: f32 = 1600.0;

    pub fn emphasized_decelerate(t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        if t == 0.0 || t == 1.0 {
            return t;
        }
        let curve = gpui_material::theme::CubicBezier::EMPHASIZED_DECELERATE;
        let coordinate = |a: f32, b: f32, u: f32| {
            let v = 1.0 - u;
            3.0 * v * v * u * a + 3.0 * v * u * u * b + u * u * u
        };
        let (mut low, mut high) = (0.0, 1.0);
        for _ in 0..16 {
            let middle = (low + high) / 2.0;
            if coordinate(curve.x1, curve.x2, middle) < t {
                low = middle;
            } else {
                high = middle;
            }
        }
        coordinate(curve.y1, curve.y2, (low + high) / 2.0)
    }
}

#[cfg(test)]
mod tests {
    use super::{ColorRole, alpha, color, theme_from_ui};
    use gpui_material::theme::MotionScheme;

    #[test]
    fn material_roles_have_distinct_surface_and_ink_pairs() {
        for dark in [false, true] {
            let surface = color(dark, ColorRole::Surface);
            let ink = color(dark, ColorRole::OnSurface);
            assert_ne!(surface.to_rgb().r, ink.to_rgb().r);
            assert_eq!(alpha(surface, 0.4).a, 0.4);
            assert_eq!(alpha(surface, 2.0).a, 1.0);
        }
    }

    #[test]
    fn baseline_matches_the_material_purple_scheme() {
        assert_eq!(color(false, ColorRole::Primary).to_rgb().r, f32::from(0x67_u8) / 255.0);
        assert_eq!(color(true, ColorRole::PrimaryContainer).to_rgb().b, f32::from(0x8B_u8) / 255.0);
    }

    #[test]
    fn the_ui_theme_keeps_its_accent_and_ink_in_material_components() {
        let theme = crate::theme::Theme {
            dark: false,
            material: crate::look::Material::Automatic,
            card: gpui::rgb(0xECE6F0).into(),
            text: gpui::rgb(0x1D1B20).into(),
            text_secondary: gpui::rgb(0x49454F).into(),
            border: gpui::rgb(0xCAC4D0).into(),
            accent: gpui::rgb(0x6750A4).into(),
            font_family: ".SystemUIFont".into(),
            animations: || true,
        };
        let material = theme_from_ui(&theme);
        assert_eq!(material.colors.color(ColorRole::Primary), super::to_argb(theme.accent));
        assert_eq!(material.colors.color(ColorRole::OnSurface), super::to_argb(theme.text));
        assert_eq!(material.motion, MotionScheme::Expressive);
    }

    #[test]
    fn emphasized_deceleration_uses_the_material_curve() {
        assert_eq!(super::motion::emphasized_decelerate(0.0), 0.0);
        assert_eq!(super::motion::emphasized_decelerate(1.0), 1.0);
        assert!((super::motion::emphasized_decelerate(0.5) - 0.950247).abs() < 0.001);
    }
}
