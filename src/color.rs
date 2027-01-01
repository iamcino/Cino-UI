//! Accent colours as stored in config files (`#rrggbb`).
//!
//! Rule: a bad value in a config file keeps the default, it never panics.

/// The curated accents, same order as `Theme.accents` in `ui/theme.slint`:
/// blue, green, orange, pink, purple, aqua. Keep the two lists in step, and add at the end.
pub const ACCENTS: [&str; 6] = ["#0a7aff", "#34c759", "#ff9500", "#ff375f", "#af52de", "#85ced1"];

/// The default accent (blue).
pub const DEFAULT_ACCENT: &str = ACCENTS[0];

/// `#rrggbb` (or `rrggbb`) to `[r, g, b]`; `None` for anything else.
pub fn parse_hex(s: &str) -> Option<[u8; 3]> {
    let s = s.trim();
    let hex = s.strip_prefix('#').unwrap_or(s);
    if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let v = u32::from_str_radix(hex, 16).ok()?;
    Some([(v >> 16) as u8, (v >> 8) as u8, v as u8])
}

/// `[r, g, b]` to lower-case `#rrggbb`.
pub fn to_hex([r, g, b]: [u8; 3]) -> String {
    format!("#{r:02x}{g:02x}{b:02x}")
}

/// Windows stores its accent as `0xAABBGGRR`; the alpha is dropped.
pub fn from_abgr(v: u32) -> [u8; 3] {
    [v as u8, (v >> 8) as u8, (v >> 16) as u8]
}

/// Parses a `#rrggbb` string into a `slint::Color`.
#[cfg(feature = "runtime")]
pub fn parse_slint(s: &str) -> Option<slint::Color> {
    parse_hex(s).map(|[r, g, b]| slint::Color::from_rgb_u8(r, g, b))
}

/// Formats a `slint::Color` as `#rrggbb` (alpha dropped).
#[cfg(feature = "runtime")]
pub fn slint_to_hex(c: slint::Color) -> String {
    to_hex([c.red(), c.green(), c.blue()])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_theme_has_the_same_accents() {
        let list = format!(": [{}];", ACCENTS.join(", "));
        assert!(include_str!("../ui/theme.slint").contains(&list), "{list}");
    }

    #[test]
    fn round_trip() {
        for a in ACCENTS {
            assert_eq!(to_hex(parse_hex(a).unwrap()), a);
        }
        assert_eq!(parse_hex("0A7AFF"), Some([0x0a, 0x7a, 0xff]));
    }

    #[test]
    fn windows_accent_is_blue_first() {
        // Windows' default blue, #0078d4.
        assert_eq!(to_hex(from_abgr(0xffd4_7800)), "#0078d4");
    }

    #[test]
    fn rejects_bad_values() {
        for bad in ["", "#", "#12345", "#1234567", "#gg0000", "blue", "#+12345"] {
            assert_eq!(parse_hex(bad), None, "{bad}");
        }
    }
}
