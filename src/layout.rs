//! Caption-strip geometry contract (Cino order 2026-12-12).
//!
//! The kit window's titlebar row holds only the window title and the caption
//! buttons. Every interactive region - menu bar, left navigation column,
//! toolbars - starts BELOW the caption strip, never inside or beside it.
//! The strip height is [`CAPTION_STRIP_HEIGHT`] logical pixels, matching the
//! Slint `FrameDefaults.state.caption-height` and the `FrameConfig` default
//! in `src/windows.rs`. Slint layouts enforce this through the `AppLayout`
//! component (`ui/chrome.slint`): the `TitleBar` row spans the full width on
//! top and the content row fills the area below it.

/// Caption-strip height in logical pixels. Single source of the contract:
/// keep in step with `caption-height` in `FrameDefaults` (`ui/chrome.slint`)
/// and `FrameConfig::default` (`src/windows.rs`).
pub const CAPTION_STRIP_HEIGHT: i32 = 44;

/// True when a content row starts at or below the strip bottom edge.
pub fn content_below_strip(content_top: i32) -> bool {
    content_top >= CAPTION_STRIP_HEIGHT
}

/// True when the rect `(item_top, item_height)` overlaps the caption strip
/// rows `[0, CAPTION_STRIP_HEIGHT)`. Empty rects never intersect.
pub fn intersects_caption_strip(item_top: i32, item_height: i32) -> bool {
    item_height > 0 && item_top < CAPTION_STRIP_HEIGHT && item_top + item_height > 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strip_height_pins_kit_defaults() {
        assert_eq!(CAPTION_STRIP_HEIGHT, 44);
        // Slint default the native frame mirrors.
        assert!(
            include_str!("../ui/chrome.slint").contains("caption-height: 44px"),
            "FrameDefaults.state.caption-height must stay 44px"
        );
        // Rust default the HWND hit-test mirrors.
        assert!(
            include_str!("windows.rs").contains("caption_height: 44,"),
            "FrameConfig::default().caption_height must stay 44"
        );
    }

    #[test]
    fn content_below_strip_boundary() {
        assert!(!content_below_strip(0), "top edge is inside the strip");
        assert!(!content_below_strip(CAPTION_STRIP_HEIGHT - 1));
        assert!(content_below_strip(CAPTION_STRIP_HEIGHT));
        assert!(content_below_strip(CAPTION_STRIP_HEIGHT + 200));
    }

    #[test]
    fn strip_intersection_cases() {
        // Full-height left column starting at the top edge: the defect shape.
        assert!(intersects_caption_strip(0, 600));
        // Menu bar overlapping the strip rows.
        assert!(intersects_caption_strip(0, 26));
        assert!(intersects_caption_strip(30, 26));
        // Content rows at and below the strip bottom edge are clear.
        assert!(!intersects_caption_strip(CAPTION_STRIP_HEIGHT, 400));
        assert!(!intersects_caption_strip(CAPTION_STRIP_HEIGHT + 1, 26));
        // Empty rects never intersect.
        assert!(!intersects_caption_strip(0, 0));
        assert!(!intersects_caption_strip(10, -5));
    }

    #[test]
    fn kit_defines_caption_strip_layout() {
        let chrome = include_str!("../ui/chrome.slint");
        assert!(
            chrome.contains("export component AppLayout"),
            "kit must provide the AppLayout caption-strip component"
        );
        assert!(
            chrome.contains("@children"),
            "AppLayout must take content children below the strip"
        );
        assert!(
            include_str!("../ui/index.slint").contains("AppLayout"),
            "AppLayout must be exported from @cino-ui"
        );
    }

    #[test]
    fn gallery_content_starts_below_caption_strip() {
        let gallery = include_str!("../examples/gallery/ui/gallery.slint");
        assert!(
            gallery.contains("AppLayout {"),
            "gallery must lay out through AppLayout so the sidebar and menu start below the caption strip"
        );
        // The old shape nested the sidebar beside the TitleBar inside one
        // HorizontalLayout; the strip row must now span the full width above
        // the content, so no Sidebar may precede the strip component.
        let strip = gallery.find("AppLayout {").unwrap();
        let sidebar = gallery.find("Sidebar {").expect("gallery keeps its Sidebar");
        assert!(
            strip < sidebar,
            "AppLayout (caption strip row) must open before the Sidebar"
        );
    }
}
