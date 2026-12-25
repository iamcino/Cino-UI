//! OS accessibility settings the Theme follows: Windows contrast themes
//! (High Contrast) and text size. The readers live in
//! [`crate::windows`] (feature `windows`); this module holds the
//! platform-neutral parts so apps and tests can use them anywhere.
//!
//! ```ignore
//! // Windows, at start-up and again on WM_SETTINGCHANGE:
//! let theme = ui.global::<Theme>();
//! match cino_ui::windows::contrast_palette() {
//!     Some(p) => {
//!         theme.set_contrast_colors(cino_ui::contrast_colors!(ContrastColors, p));
//!         theme.set_high_contrast(true);
//!     }
//!     None => theme.set_high_contrast(false),
//! }
//! theme.set_text_scale(cino_ui::windows::text_scale_factor());
//! ```

/// The eight colours of a contrast theme, the Rust side of the Slint
/// `ContrastColors` struct (same fields, snake case).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ContrastPalette {
    pub window: slint::Color,
    pub window_text: slint::Color,
    pub hotlight: slint::Color,
    pub gray_text: slint::Color,
    pub highlight: slint::Color,
    pub highlight_text: slint::Color,
    pub button_face: slint::Color,
    pub button_text: slint::Color,
}

impl ContrastPalette {
    /// Windows 11 "Aquatic" (dark), the Theme's default palette.
    pub const AQUATIC: [u32; 8] = [
        0x202020, 0xffffff, 0x75e9fc, 0xa6a6a6, 0x8ee3f0, 0x263b50, 0x202020, 0xffffff,
    ];
    /// Windows 11 "Desert" (light).
    pub const DESERT: [u32; 8] = [
        0xfffaef, 0x3d3d3d, 0x1c5e75, 0x676767, 0x903909, 0xfff5e3, 0xfffaef, 0x202020,
    ];

    /// From eight `0xRRGGBB` values in field order.
    pub fn from_rgb(c: [u32; 8]) -> Self {
        let col = |v: u32| slint::Color::from_rgb_u8((v >> 16) as u8, (v >> 8) as u8, v as u8);
        Self {
            window: col(c[0]),
            window_text: col(c[1]),
            hotlight: col(c[2]),
            gray_text: col(c[3]),
            highlight: col(c[4]),
            highlight_text: col(c[5]),
            button_face: col(c[6]),
            button_text: col(c[7]),
        }
    }

    /// From eight Win32 `COLORREF` values (`0x00BBGGRR`) in field order.
    pub fn from_colorref(c: [u32; 8]) -> Self {
        Self::from_rgb(c.map(|v| ((v & 0xff) << 16) | (v & 0xff00) | ((v >> 16) & 0xff)))
    }
}

/// Builds the app's generated `ContrastColors` struct from a
/// [`ContrastPalette`]: `cino_ui::contrast_colors!(ContrastColors, palette)`.
#[macro_export]
macro_rules! contrast_colors {
    ($ty:ident, $p:expr) => {{
        let p: $crate::accessibility::ContrastPalette = $p;
        $ty {
            window: p.window,
            window_text: p.window_text,
            hotlight: p.hotlight,
            gray_text: p.gray_text,
            highlight: p.highlight,
            highlight_text: p.highlight_text,
            button_face: p.button_face,
            button_text: p.button_text,
        }
    }};
}

/// The OS settings the kit follows on its own: less transparency, a contrast
/// theme, the text size and less motion. [`os_settings`] reads them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OsSettings {
    pub reduced_transparency: bool,
    pub contrast: Option<ContrastPalette>,
    pub text_scale: f32,
    /// "Animation effects" is off.
    pub reduced_motion: bool,
}

impl Default for OsSettings {
    fn default() -> Self {
        Self { reduced_transparency: false, contrast: None, text_scale: 1.0, reduced_motion: false }
    }
}

/// Reads [`OsSettings`] from Windows (feature `windows`). Elsewhere, or
/// without the feature, the defaults: nothing to follow.
pub fn os_settings() -> OsSettings {
    #[cfg(all(windows, feature = "windows"))]
    {
        OsSettings {
            reduced_transparency: crate::windows::should_reduce_transparency(),
            contrast: crate::windows::contrast_palette(),
            text_scale: crate::windows::text_scale_factor(),
            reduced_motion: !crate::windows::is_animation_enabled(),
        }
    }
    #[cfg(not(all(windows, feature = "windows")))]
    {
        OsSettings::default()
    }
}

/// Windows stores text size as a percentage (`TextScaleFactor`, 100 to
/// 225). Returns the factor for `Theme.text-scale`, clamped to that range;
/// out-of-range or missing values give 1.0.
pub fn text_scale_from_percent(percent: Option<u32>) -> f32 {
    match percent {
        Some(p) if (100..=225).contains(&p) => p as f32 / 100.0,
        _ => 1.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colorref_is_bgr() {
        let p = ContrastPalette::from_colorref([0x0000ff, 0, 0, 0, 0x00ff00, 0, 0, 0xff0000]);
        assert_eq!(p.window, slint::Color::from_rgb_u8(255, 0, 0));
        assert_eq!(p.highlight, slint::Color::from_rgb_u8(0, 255, 0));
        assert_eq!(p.button_text, slint::Color::from_rgb_u8(0, 0, 255));
    }

    #[test]
    fn text_scale_is_clamped_to_windows_range() {
        assert_eq!(text_scale_from_percent(None), 1.0);
        assert_eq!(text_scale_from_percent(Some(100)), 1.0);
        assert_eq!(text_scale_from_percent(Some(150)), 1.5);
        assert_eq!(text_scale_from_percent(Some(225)), 2.25);
        assert_eq!(text_scale_from_percent(Some(90)), 1.0);
        assert_eq!(text_scale_from_percent(Some(400)), 1.0);
    }
}
