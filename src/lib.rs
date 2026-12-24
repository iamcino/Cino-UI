//! # cino-ui
//!
//! Cino's shared Slint UI library, distilled from UDM and Yeager.
//!
//! * `ui/` holds the Slint components. A build script registers them as the
//!   `@cino-ui` library with [`library_paths`], and `.slint` files then
//!   `import { Theme, Switch } from "@cino-ui";`.
//! * The Rust modules hold what the components need on the Rust side:
//!   [`color`] (accent `#rrggbb` <-> colour), [`tray`] (tray icon recoloured in
//!   the accent), [`layout`] (caption-strip contract), with features `winit` /
//!   `windows` the frameless window helpers and Windows chrome,
//!   [`accessibility`] (contrast theme palette, text size), [`prefs`] (saved
//!   Appearance choices and the `bootstrap!` macro), [`haptics`] (touch
//!   feedback, Android with feature `android`), and, with
//!   feature `glass-optics`, [`glass`] (CPU lens renderer for showcases).
//!   Feature `materials` adds `material` (porcelain, glass, paper and ink
//!   surfaces) and `sound` (their interface sounds).
//!
//! See README.md for the step-by-step guide.

use std::collections::HashMap;
use std::path::PathBuf;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
#[cfg(feature = "runtime")]
pub mod accessibility;
#[cfg(feature = "runtime")]
mod os_events;
#[cfg(feature = "runtime")]
pub mod prefs;
pub mod chart;
pub mod color;
#[cfg(feature = "glass-optics")]
pub mod glass;
#[cfg(feature = "render")]
pub mod render;
pub mod haptics;
pub mod layout;
#[cfg(feature = "runtime")]
#[doc(hidden)]
pub mod live;
#[cfg(feature = "materials")]
mod ember;
#[cfg(feature = "materials")]
mod lacquer;
#[cfg(feature = "materials")]
pub mod material;
#[cfg(feature = "materials")]
pub mod scene;
#[cfg(feature = "materials")]
pub mod season;
#[cfg(feature = "materials")]
pub mod sound;
#[cfg(feature = "materials")]
mod wool;
pub mod tray;

#[cfg(feature = "winit")]
pub mod window;

#[cfg(all(windows, feature = "windows"))]
pub mod windows;

/// The name `.slint` files import the library by: `"@cino-ui"`.
pub const LIBRARY_NAME: &str = "cino-ui";
/// Library name for the optional font packs (`ui/fonts`).
pub const FONTS_LIBRARY_NAME: &str = "cino-ui-fonts";

/// Folder holding the library's `.slint` files and fonts.
pub fn ui_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("ui")
}

/// Library paths for `slint_build::CompilerConfiguration::with_library_paths`:
/// maps `@cino-ui` to `ui/index.slint` and `@cino-ui-fonts` to the optional
/// font packs in `ui/fonts` (`import { IbmPlexSans } from
/// "@cino-ui-fonts/ibm-plex-sans.slint";` embeds that pack only).
///
/// ```ignore
/// // build.rs
/// let config = slint_build::CompilerConfiguration::new()
///     .with_library_paths(cino_ui::library_paths());
/// slint_build::compile_with_config("ui/app.slint", config).unwrap();
/// ```
pub fn library_paths() -> HashMap<String, PathBuf> {
    // Cargo rebuilds the app when a library file changes.
    println!("cargo:rerun-if-changed={}", ui_dir().display());
    HashMap::from([
        (LIBRARY_NAME.to_string(), ui_dir().join("index.slint")),
        (FONTS_LIBRARY_NAME.to_string(), ui_dir().join("fonts")),
    ])
}
