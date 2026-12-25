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
//! contrast theme, text size) and follows them when they change;
//! saves the choices whenever `AppearanceGroup` changes one
//! (`AppearanceEvents.changed`), and applies a picked accent
//! (`AppearanceEvents.accent-picked`). It also follows the system's dark
//! mode, display language and accent ([`os_look`]) for whichever of them the
//! user left on Auto, and calls `AppearanceEvents.os-changed` when that
//! changes one while the app runs. The window frame and the Mica /
//! glass backdrop stay with the app (`windows::bind_frame`,
//! `windows::set_window_backdrop`).
//!
//! The file is a few `key = value` lines in `%APPDATA%\<app>\appearance.ini`
//! on Windows, `$XDG_CONFIG_HOME/<app>/` or `~/.config/<app>/` elsewhere.
//! Unknown keys and bad values are ignored, so an older or newer kit can
//! read it. Without a file (the first start) everything is on Auto
//! ([`Appearance::first_run`]); a file from before Auto keeps its choices.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;

use crate::accessibility::{os_settings, OsSettings};

/// File name inside the app's config folder.
pub const FILE_NAME: &str = "appearance.ini";

/// How often [`watch_os`] checks the OS settings again where nothing tells
/// about a change. On Windows see [`FALLBACK_POLL`].
pub const OS_POLL: Duration = Duration::from_secs(3);

/// How often [`watch_look`] checks the system's dark mode, language and
/// accent where nothing tells about a change. On Windows see
/// [`FALLBACK_POLL`].
pub const LOOK_POLL: Duration = Duration::from_secs(1);

/// How often both check on Windows (feature `windows`), where a changed
/// setting already starts a check: only for a change that was not announced.
pub const FALLBACK_POLL: Duration = Duration::from_secs(30);

/// Runs `check` when the system announces a change, and on a timer: every
/// [`FALLBACK_POLL`], or every `poll` where nothing is announced.
fn watch(poll: Duration, check: impl Fn() + 'static) -> slint::Timer {
    // The timer owns the check, so dropping the timer ends both.
    let check: Rc<dyn Fn()> = Rc::new(check);
    let every = if crate::os_events::listen(&check) { FALLBACK_POLL } else { poll };
    let timer = slint::Timer::default();
    timer.start(slint::TimerMode::Repeated, every, move || check());
    timer
}

/// The family `Theme.font` starts with: Inter, bundled with the kit.
pub const DEFAULT_FONT: &str = "Inter";

/// The choices `AppearanceGroup` offers, as they are saved.
#[derive(Clone, Debug, PartialEq)]
pub struct Appearance {
    /// `Material.kind`, when a material was chosen. A file from before 0.19 with Liquid
    /// Glass reads as glass (1).
    pub material: Option<i32>,
    pub dark: bool,
    /// `#rrggbb`.
    pub accent: String,
    /// `Material.clarity`: how much of the desktop shows through glass.
    pub clarity: f32,
    pub frosted: bool,
    /// `Lang.english`.
    pub english: bool,
    /// `Theme.font`, the interface font family.
    pub font: String,
    /// `Theme.compact`, the compact density.
    pub compact: bool,
    /// Follow the system's dark mode; `dark` then only counts where the
    /// system's value is not known.
    pub auto_dark: bool,
    /// Follow the system's display language, as `auto_dark`.
    pub auto_language: bool,
    /// Follow the system's accent, as `auto_dark`.
    pub auto_accent: bool,
}

impl Default for Appearance {
    fn default() -> Self {
        Self {
            material: None,
            dark: true,
            accent: crate::color::DEFAULT_ACCENT.to_string(),
            clarity: 0.5,
            frosted: false,
            english: false,
            font: DEFAULT_FONT.to_string(),
            compact: false,
            auto_dark: false,
            auto_language: false,
            auto_accent: false,
        }
    }
}

impl Appearance {
    /// The choices of a user who has not made any: the defaults, with dark
    /// mode, language and accent on Auto.
    pub fn first_run() -> Self {
        Self { auto_dark: true, auto_language: true, auto_accent: true, ..Self::default() }
    }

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
                "material" => a.material = int(6).or(a.material),
                // Liquid Glass until 0.18: Glass is the material that took it over.
                "family" if value == "1" => a.material = a.material.or(Some(1)),
                "dark" => a.dark = flag().unwrap_or(a.dark),
                "accent" => {
                    if let Some(rgb) = crate::color::parse_hex(value) {
                        a.accent = crate::color::to_hex(rgb);
                    }
                }
                "clarity" => {
                    if let Some(v) = value.parse::<f32>().ok().filter(|v| v.is_finite()) {
                        a.clarity = v.clamp(0.0, 1.0);
                    }
                }
                "frosted" => a.frosted = flag().unwrap_or(a.frosted),
                "english" => a.english = flag().unwrap_or(a.english),
                "compact" => a.compact = flag().unwrap_or(a.compact),
                "auto-dark" => a.auto_dark = flag().unwrap_or(a.auto_dark),
                "auto-language" => a.auto_language = flag().unwrap_or(a.auto_language),
                "auto-accent" => a.auto_accent = flag().unwrap_or(a.auto_accent),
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
        let material = self.material.map(|m| format!("material = {m}\n")).unwrap_or_default();
        format!(
            "# cino-ui appearance\n{material}dark = {}\naccent = {}\nclarity = {:.2}\nfrosted = {}\nenglish = {}\nfont = {}\ncompact = {}\nauto-dark = {}\nauto-language = {}\nauto-accent = {}\n",
            self.dark,
            self.accent,
            self.clarity,
            self.frosted,
            self.english,
            self.font,
            self.compact,
            self.auto_dark,
            self.auto_language,
            self.auto_accent
        )
    }

    /// Reads the file. Missing gives [`Appearance::first_run`], unreadable
    /// the defaults.
    pub fn load(path: &Path) -> Self {
        match std::fs::read_to_string(path) {
            Ok(text) => Self::parse(&text),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Self::first_run(),
            Err(_) => Self::default(),
        }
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

/// Calls `apply` with the OS settings whenever they change: right after the
/// change on Windows, else checking every [`OS_POLL`]. Keep the returned timer alive (the [`Kit`] does).
pub fn watch_os(initial: OsSettings, apply: impl Fn(OsSettings) + 'static) -> slint::Timer {
    let last = Rc::new(RefCell::new(initial));
    watch(OS_POLL, move || {
        let now = os_settings();
        if *last.borrow() != now {
            *last.borrow_mut() = now;
            apply(now);
        }
    })
}

/// What the system uses for the choices that can be on Auto. `None`: not
/// known here, so `AppearanceGroup` does not offer Auto for it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct OsLook {
    pub dark: Option<bool>,
    pub english: Option<bool>,
    pub accent: Option<[u8; 3]>,
}

/// Reads [`OsLook`] from Windows (feature `windows`). Elsewhere, or without
/// the feature, nothing is known.
pub fn os_look() -> OsLook {
    #[cfg(all(windows, feature = "windows"))]
    {
        OsLook {
            dark: Some(crate::windows::windows_prefers_dark()),
            english: Some(!crate::windows::windows_is_vietnamese()),
            accent: crate::windows::windows_accent(),
        }
    }
    #[cfg(not(all(windows, feature = "windows")))]
    {
        OsLook::default()
    }
}

/// Whether a Windows language id is Vietnamese, whatever the region.
pub fn langid_is_vietnamese(langid: u16) -> bool {
    langid & 0x3ff == 0x2a
}

/// Calls `apply` with the system's look whenever it changes: right after the
/// change on Windows, else checking every [`LOOK_POLL`]. Keep the returned timer alive (the [`Kit`] does).
pub fn watch_look(initial: OsLook, apply: impl Fn(OsLook) + 'static) -> slint::Timer {
    let last = std::cell::Cell::new(initial);
    watch(LOOK_POLL, move || {
        let now = os_look();
        if last.replace(now) != now {
            apply(now);
        }
    })
}

/// Hands an [`OsLook`] to the app's `AppearanceEvents` global. For apps that
/// do not use [`bootstrap!`]; call `invoke_follow_os()` after it.
///
/// `cino_ui::set_os_look!(ui.global::<AppearanceEvents>(), look)`
#[macro_export]
macro_rules! set_os_look {
    ($events:expr, $look:expr) => {{
        let (events, look): (_, $crate::prefs::OsLook) = ($events, $look);
        events.set_has_os_dark(look.dark.is_some());
        events.set_has_os_language(look.english.is_some());
        events.set_has_os_accent(look.accent.is_some());
        if let Some(dark) = look.dark {
            events.set_os_dark(dark);
        }
        if let Some(english) = look.english {
            events.set_os_english(english);
        }
        if let Some([r, g, b]) = look.accent {
            events.set_os_accent(::slint::Color::from_rgb_u8(r, g, b));
        }
    }};
}

/// The material to keep for the next start: the one that is on, or what was kept
/// before while a season (4 or 5) is on, because a season ends by itself.
pub fn lasting_material(on: i32, kept: Option<i32>) -> Option<i32> {
    if matches!(on, 4 | 5) { kept } else { Some(on) }
}

/// What [`bootstrap!`] returns: the choices it loaded, where it saves them,
/// and the OS watch. Drop it to stop watching.
pub struct Kit {
    pub appearance: Appearance,
    pub path: Option<PathBuf>,
    _watches: [slint::Timer; 2],
}

impl Kit {
    #[doc(hidden)]
    pub fn new(appearance: Appearance, path: Option<PathBuf>, watches: [slint::Timer; 2]) -> Self {
        Self { appearance, path, _watches: watches }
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
            .unwrap_or_else($crate::prefs::Appearance::first_run);
        {
            let theme = ui.global::<Theme>();
            theme.set_dark(appearance.dark);
            if let Some(c) = $crate::color::parse_slint(&appearance.accent) {
                theme.set_accent(c);
            }
            theme.set_frosted(appearance.frosted);
            theme.set_font(appearance.font.as_str().into());
            theme.set_compact(appearance.compact);
            ui.global::<Lang>().set_english(appearance.english);
        }
        let first_look = $crate::prefs::os_look();
        {
            let events = ui.global::<AppearanceEvents>();
            if let Some(material) = appearance.material {
                events.set_material(material);
            }
            events.set_clarity(appearance.clarity);
            events.set_auto_dark(appearance.auto_dark);
            events.set_auto_language(appearance.auto_language);
            events.set_auto_accent(appearance.auto_accent);
            $crate::set_os_look!(&events, first_look);
            events.invoke_apply_auto();
        }
        let apply_look = {
            let weak = ui.as_weak();
            move |look: $crate::prefs::OsLook| {
                let Some(ui) = weak.upgrade() else { return };
                let events = ui.global::<AppearanceEvents>();
                $crate::set_os_look!(&events, look);
                events.invoke_follow_os();
            }
        };
        let apply_os = {
            let weak = ui.as_weak();
            let less_motion = ::std::cell::Cell::new(false);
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
                // Only when it changes: the app may offer a choice of its own.
                if less_motion.replace(os.reduced_motion) != os.reduced_motion {
                    ui.global::<AppearanceEvents>().set_reduced_motion(os.reduced_motion);
                }
            }
        };
        let first = $crate::accessibility::os_settings();
        apply_os(first);
        let save = {
            let weak = ui.as_weak();
            let path = path.clone();
            let material = appearance.material;
            move || {
                let (Some(ui), Some(path)) = (weak.upgrade(), path.as_deref()) else { return };
                let theme = ui.global::<Theme>();
                let events = ui.global::<AppearanceEvents>();
                let now = $crate::prefs::Appearance {
                    material: $crate::prefs::lasting_material(events.get_material(), material),
                    dark: theme.get_dark(),
                    accent: $crate::color::slint_to_hex(theme.get_accent()),
                    clarity: events.get_clarity(),
                    frosted: theme.get_frosted(),
                    english: ui.global::<Lang>().get_english(),
                    font: theme.get_font().to_string(),
                    compact: theme.get_compact(),
                    auto_dark: events.get_auto_dark(),
                    auto_language: events.get_auto_language(),
                    auto_accent: events.get_auto_accent(),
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
        $crate::prefs::Kit::new(
            appearance,
            path,
            [$crate::prefs::watch_os(first, apply_os), $crate::prefs::watch_look(first_look, apply_look)],
        )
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
            material: Some(2),
            dark: false,
            accent: "#34c759".into(),
            clarity: 0.05,
            frosted: true,
            english: true,
            font: "Be Vietnam Pro".into(),
            compact: true,
            auto_dark: true,
            auto_language: true,
            auto_accent: true,
        };
        assert_eq!(Appearance::parse(&a.to_text()), a);
    }

    #[test]
    fn bad_or_unknown_lines_keep_the_defaults() {
        let a = Appearance::parse(
            "material = 7\ndark = maybe\naccent = blue\nclarity = 3\nfuture = 1\nno equals sign\n",
        );
        let d = Appearance::default();
        assert_eq!(a.material, d.material);
        assert_eq!(a.dark, d.dark);
        assert_eq!(a.accent, d.accent);
        assert_eq!(a.clarity, 1.0); // clamped, not dropped
        assert_eq!(Appearance::parse("font =\n").font, DEFAULT_FONT);
        assert_eq!(Appearance::parse(&format!("font = {}\n", "x".repeat(65))).font, DEFAULT_FONT);
    }

    #[test]
    fn liquid_glass_becomes_the_glass_material() {
        assert_eq!(Appearance::parse("family = 1\nglass-style = 2\n").material, Some(1));
        assert_eq!(Appearance::parse("family = 0\n").material, None);
        assert_eq!(Appearance::parse("material = 3\nfamily = 1\n").material, Some(3));
    }

    #[test]
    fn a_season_is_not_kept() {
        assert_eq!(lasting_material(4, Some(1)), Some(1));
        assert_eq!(lasting_material(5, None), None);
        assert_eq!(lasting_material(2, Some(1)), Some(2));
    }

    #[test]
    fn only_a_missing_file_starts_on_auto() {
        let none = Path::new("no-such-folder").join(FILE_NAME);
        let a = Appearance::load(&none);
        assert!(a.auto_dark && a.auto_language && a.auto_accent);
        // A file from before Auto keeps what the user chose.
        let old = Appearance::parse("dark = false\nenglish = true\naccent = #ff9500\n");
        assert!(!old.auto_dark && !old.auto_language && !old.auto_accent);
        assert_eq!((old.dark, old.english, old.accent.as_str()), (false, true, "#ff9500"));
    }

    #[test]
    fn vietnamese_language_ids() {
        assert!(langid_is_vietnamese(0x042a)); // vi-VN
        assert!(!langid_is_vietnamese(0x0409)); // en-US
        assert!(!langid_is_vietnamese(0x0411)); // ja-JP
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
