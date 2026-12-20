//! The user's Appearance choices, saved per app, and [`bootstrap!`]: one
//! call that wires an app window to the kit.
//!
//! ```ignore
//! // app.slint must re-export what the macro drives:
//! //   export { Theme, Lang, AppearanceEvents } from "@cino-ui";
//! let ui = AppWindow::new()?;
//! let kit = cino_ui::bootstrap!(ui, "my-app");
//! ui.run()?;
//! drop(kit); // keep it alive while the window runs
//! ```
//!
//! What it does, in order: loads the saved [`Appearance`] (or the defaults)
//! and sets `Theme` and `Lang` from it; applies the OS settings the Theme
//! follows ([`crate::accessibility::os_settings`]: less transparency, a
//! contrast theme, text size) and checks them again every few seconds;
//! saves the choices whenever `AppearanceGroup` changes one
//! (`AppearanceEvents.changed`), and applies a picked accent
//! (`AppearanceEvents.accent-picked`). The window frame and the Mica /
//! glass backdrop stay with the app (`windows::bind_frame`,
//! `windows::set_window_backdrop`).
//!
//! The file is a few `key = value` lines in `%APPDATA%\<app>\appearance.ini`
//! on Windows, `$XDG_CONFIG_HOME/<app>/` or `~/.config/<app>/` elsewhere.
//! Unknown keys and bad values are ignored, so an older or newer kit can
//! read it.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;

use crate::accessibility::{os_settings, OsSettings};

/// File name inside the app's config folder.
pub const FILE_NAME: &str = "appearance.ini";

/// How often [`watch_os`] checks the OS settings again.
pub const OS_POLL: Duration = Duration::from_secs(3);

/// The family `Theme.font` starts with: Inter, bundled with the kit.
pub const DEFAULT_FONT: &str = "Inter";

/// The choices `AppearanceGroup` offers, as they are saved.
#[derive(Clone, Debug, PartialEq)]
pub struct Appearance {
    /// `Theme.family`: 0 Cinder, 1 Liquid Glass.
    pub family: i32,
    pub dark: bool,
    /// `#rrggbb`.
    pub accent: String,
    pub glass_style: i32,
    pub glass_opacity: f32,
    pub glass_icon_style: i32,
    pub frosted: bool,
    /// `Lang.english`.
    pub english: bool,
    /// `Theme.font`, the interface font family.
    pub font: String,
    /// `Theme.compact`, the compact density.
    pub compact: bool,
}

impl Default for Appearance {
    fn default() -> Self {
        Self {
            family: 0,
            dark: true,
            accent: crate::color::DEFAULT_ACCENT.to_string(),
            glass_style: 0,
            glass_opacity: 0.45,
            glass_icon_style: 1,
            frosted: false,
            english: false,
            font: DEFAULT_FONT.to_string(),
            compact: false,
        }
    }
}

impl Appearance {
    /// Reads `key = value` lines over the defaults. Anything it cannot use
    /// is skipped.
    pub fn parse(text: &str) -> Self {
        let mut a = Self::default();
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let Some((key, value)) = line.split_once('=') else { continue };
            let value = value.trim();
            let int = |max: i32| value.parse::<i32>().ok().filter(|v| (0..=max).contains(v));
            let flag = || match value {
                "true" => Some(true),
                "false" => Some(false),
                _ => None,
            };
            match key.trim() {
                "family" => a.family = int(1).unwrap_or(a.family),
                "dark" => a.dark = flag().unwrap_or(a.dark),
                "accent" => {
                    if let Some(rgb) = crate::color::parse_hex(value) {
                        a.accent = crate::color::to_hex(rgb);
                    }
                }
                "glass-style" => a.glass_style = int(2).unwrap_or(a.glass_style),
                "glass-opacity" => {
                    if let Some(v) = value.parse::<f32>().ok().filter(|v| v.is_finite()) {
                        a.glass_opacity = v.clamp(0.0, 1.0);
                    }
                }
                "glass-icon-style" => a.glass_icon_style = int(2).unwrap_or(a.glass_icon_style),
                "frosted" => a.frosted = flag().unwrap_or(a.frosted),
                "english" => a.english = flag().unwrap_or(a.english),
                "compact" => a.compact = flag().unwrap_or(a.compact),
                // A family name: printable, one line, not too long.
                "font" if !value.is_empty() && value.len() <= 64 && !value.chars().any(char::is_control) => {
                    a.font = value.to_string();
                }
                _ => {}
            }
        }
        a
    }

    /// The file's text, one `key = value` line each.
    pub fn to_text(&self) -> String {
        format!(
            "# cino-ui appearance\nfamily = {}\ndark = {}\naccent = {}\nglass-style = {}\nglass-opacity = {:.2}\nglass-icon-style = {}\nfrosted = {}\nenglish = {}\nfont = {}\ncompact = {}\n",
            self.family,
            self.dark,
            self.accent,
            self.glass_style,
            self.glass_opacity,
            self.glass_icon_style,
            self.frosted,
            self.english,
            self.font,
            self.compact
        )
    }

    /// Reads the file, or the defaults when it is missing or unreadable.
    pub fn load(path: &Path) -> Self {
        std::fs::read_to_string(path).map(|t| Self::parse(&t)).unwrap_or_default()
    }

    /// Writes the file (and its folder) through a temporary file, so a
    /// crash mid-write never leaves half a file.
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let tmp = path.with_extension("ini.tmp");
        std::fs::write(&tmp, self.to_text())?;
        std::fs::rename(&tmp, path)
    }
}

/// `<config folder>/<app_id>/appearance.ini`, or `None` when `app_id` is not
/// a plain folder name (letters, digits, `.`, `_`, `-`) or no config folder
/// is known.
pub fn default_path(app_id: &str) -> Option<PathBuf> {
    let plain = !app_id.is_empty()
        && app_id != "."
        && app_id != ".."
        && app_id.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'));
    if !plain {
        return None;
    }
    let base = if cfg!(windows) {
        std::env::var_os("APPDATA").map(PathBuf::from)
    } else {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
    }?;
    Some(base.join(app_id).join(FILE_NAME))
}

/// Calls `apply` with the OS settings whenever they change, checking every
/// [`OS_POLL`]. Keep the returned timer alive (the [`Kit`] does).
pub fn watch_os(initial: OsSettings, apply: impl Fn(OsSettings) + 'static) -> slint::Timer {
    let last = Rc::new(RefCell::new(initial));
    let timer = slint::Timer::default();
    timer.start(slint::TimerMode::Repeated, OS_POLL, move || {
        let now = os_settings();
        if *last.borrow() != now {
            *last.borrow_mut() = now;
            apply(now);
        }
    });
    timer
}

/// What [`bootstrap!`] returns: the choices it loaded, where it saves them,
/// and the OS watch. Drop it to stop watching.
pub struct Kit {
    pub appearance: Appearance,
    pub path: Option<PathBuf>,
    _os_watch: slint::Timer,
}

impl Kit {
    #[doc(hidden)]
    pub fn new(appearance: Appearance, path: Option<PathBuf>, os_watch: slint::Timer) -> Self {
        Self { appearance, path, _os_watch: os_watch }
    }
}

/// Wires an app window to the kit in one call; see the [module docs](self).
///
/// `cino_ui::bootstrap!(ui, "app-id")` saves to [`default_path`];
/// `cino_ui::bootstrap!(ui, path: Some(path))` to a file of your choice, and
/// `path: None` saves nothing. The app's root `.slint` must re-export the
/// globals `Theme`, `Lang` and `AppearanceEvents` from `@cino-ui`
/// (`ContrastColors` comes with `Theme`).
#[macro_export]
macro_rules! bootstrap {
    ($ui:expr, path: $path:expr) => {{
        use ::slint::ComponentHandle as _;
        let ui = &$ui;
        let path: ::std::option::Option<::std::path::PathBuf> = $path;
        let appearance = path
            .as_deref()
            .map($crate::prefs::Appearance::load)
            .unwrap_or_default();
        {
            let theme = ui.global::<Theme>();
            theme.set_family(appearance.family);
            theme.set_dark(appearance.dark);
            if let Some(c) = $crate::color::parse_slint(&appearance.accent) {
                theme.set_accent(c);
            }
            theme.set_glass_style(appearance.glass_style);
            theme.set_glass_opacity(appearance.glass_opacity);
            theme.set_glass_icon_style(appearance.glass_icon_style);
            theme.set_frosted(appearance.frosted);
            theme.set_font(appearance.font.as_str().into());
            theme.set_compact(appearance.compact);
            ui.global::<Lang>().set_english(appearance.english);
        }
        let apply_os = {
            let weak = ui.as_weak();
            move |os: $crate::accessibility::OsSettings| {
                let Some(ui) = weak.upgrade() else { return };
                let theme = ui.global::<Theme>();
                theme.set_reduced_transparency(os.reduced_transparency);
                match os.contrast {
                    Some(p) => {
                        theme.set_contrast_colors($crate::contrast_colors!(ContrastColors, p));
                        theme.set_high_contrast(true);
                    }
                    None => theme.set_high_contrast(false),
                }
                theme.set_text_scale(os.text_scale);
            }
        };
        let first = $crate::accessibility::os_settings();
        apply_os(first);
        let save = {
            let weak = ui.as_weak();
            let path = path.clone();
            move || {
                let (Some(ui), Some(path)) = (weak.upgrade(), path.as_deref()) else { return };
                let theme = ui.global::<Theme>();
                let now = $crate::prefs::Appearance {
                    family: theme.get_family(),
                    dark: theme.get_dark(),
                    accent: $crate::color::slint_to_hex(theme.get_accent()),
                    glass_style: theme.get_glass_style(),
                    glass_opacity: theme.get_glass_opacity(),
                    glass_icon_style: theme.get_glass_icon_style(),
                    frosted: theme.get_frosted(),
                    english: ui.global::<Lang>().get_english(),
                    font: theme.get_font().to_string(),
                    compact: theme.get_compact(),
                };
                // A failed save only loses the choice for the next start.
                let _ = now.save(path);
            }
        };
        let events = ui.global::<AppearanceEvents>();
        events.on_changed({
            let save = save.clone();
            move || save()
        });
        events.on_accent_picked({
            let weak = ui.as_weak();
            move |c| {
                if let Some(ui) = weak.upgrade() {
                    ui.global::<Theme>().set_accent(c);
                }
                save();
            }
        });
        $crate::prefs::Kit::new(appearance, path, $crate::prefs::watch_os(first, apply_os))
    }};
    ($ui:expr, $app_id:expr) => {
        $crate::bootstrap!($ui, path: $crate::prefs::default_path($app_id))
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_round_trips() {
        let a = Appearance {
            family: 1,
            dark: false,
            accent: "#34c759".into(),
            glass_style: 2,
            glass_opacity: 0.05,
            glass_icon_style: 0,
            frosted: true,
            english: true,
            font: "Be Vietnam Pro".into(),
            compact: true,
        };
        assert_eq!(Appearance::parse(&a.to_text()), a);
    }

    #[test]
    fn bad_or_unknown_lines_keep_the_defaults() {
        let a = Appearance::parse(
            "family = 7\ndark = maybe\naccent = blue\nglass-opacity = 3\nfuture = 1\nno equals sign\n",
        );
        let d = Appearance::default();
        assert_eq!(a.family, d.family);
        assert_eq!(a.dark, d.dark);
        assert_eq!(a.accent, d.accent);
        assert_eq!(a.glass_opacity, 1.0); // clamped, not dropped
        assert_eq!(Appearance::parse("font =\n").font, DEFAULT_FONT);
        assert_eq!(Appearance::parse(&format!("font = {}\n", "x".repeat(65))).font, DEFAULT_FONT);
    }

    #[test]
    fn app_id_must_be_a_plain_folder_name() {
        for bad in ["", ".", "..", "../x", "a/b", "a\\b", "c:x"] {
            assert_eq!(default_path(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn save_then_load() {
        let dir = std::env::temp_dir().join(format!("cino-ui-prefs-{}", std::process::id()));
        let path = dir.join("nested").join(FILE_NAME);
        let a = Appearance { dark: false, english: true, ..Default::default() };
        a.save(&path).unwrap();
        assert_eq!(Appearance::load(&path), a);
        assert!(!path.with_extension("ini.tmp").exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
