//! Optional parts of SidebarItem, Badge, StatTile, PageHeader and
//! ProgressBar (0.14.3): counts, icons, the small tile, flush headers and
//! the bar's success state, thickness and movement.

use crate::{DataPartsProbe, Lang, Motion, Theme};
use i_slint_backend_testing::{AccessibleRole, ElementHandle, ElementQuery};
use slint::ComponentHandle;
use std::time::Duration;

fn probe() -> DataPartsProbe {
    i_slint_backend_testing::init_no_event_loop();
    let ui = DataPartsProbe::new().unwrap();
    ui.global::<Lang>().set_english(true);
    ui.window().set_size(slint::LogicalSize::new(520., 620.));
    ui.show().unwrap();
    ui
}

fn find(ui: &DataPartsProbe, role: AccessibleRole, label: &str) -> ElementHandle {
    ElementQuery::from_root(ui)
        .match_descendants()
        .match_accessible_role(role)
        .match_accessible_label(label)
        .find_first()
        .unwrap_or_else(|| panic!("no {role:?} {label:?}"))
}

#[test]
fn sidebar_count_is_read_after_the_label() {
    let ui = probe();
    find(&ui, AccessibleRole::ListItem, "Active, 3");
    let long = find(&ui, AccessibleRole::ListItem, "A category with a very long name, 1204");
    let plain = find(&ui, AccessibleRole::ListItem, "Plain");
    assert_eq!(long.size().width, plain.size().width, "a long label elides, the row keeps its width");
}

#[test]
fn small_tiles_fit_three_across_520_and_share_a_height() {
    let ui = probe();
    let heights = [ui.get_tile_1(), ui.get_tile_2(), ui.get_tile_3()];
    assert!(heights[0] <= 79.0, "{heights:?}");
    assert!(heights.iter().all(|h| (h - heights[0]).abs() < 0.5), "{heights:?}");
    // A very long number elides instead of widening the tile.
    let width = ui.get_tile_width();
    ui.set_large_values(true);
    assert_eq!(ui.get_tile_width(), width);
    assert!(ui.get_tile_min() < width, "{} < {width}", ui.get_tile_min());
}

#[test]
fn tile_reads_its_note() {
    let ui = probe();
    let tile = find(&ui, AccessibleRole::Text, "128.4 KiB Downloaded");
    assert_eq!(tile.accessible_description().unwrap(), "of 335.3 KiB");
    let full = find(&ui, AccessibleRole::Text, "34 Files");
    assert_eq!(full.accessible_description().unwrap(), "2 new, +6%");
}

#[test]
fn a_flush_header_drops_only_the_top_and_side_padding() {
    let ui = probe();
    let top = ui.get_header_inset() - ui.get_header_flush();
    assert!((top - 24.0).abs() < 0.5, "{top}");
}

#[test]
fn badge_makes_room_for_its_icon_only_when_set() {
    let ui = probe();
    let extra = ui.get_badge_icon() - ui.get_badge_plain();
    assert!((extra - 16.0).abs() < 0.5, "12px icon and 4px gap: {extra}");
}

#[test]
fn bar_height_and_success() {
    let ui = probe();
    assert_eq!((ui.get_bar(), ui.get_bar_default()), (6.0, 8.0));
    let done = find(&ui, AccessibleRole::ProgressIndicator, "Finished");
    assert_eq!(done.accessible_description().unwrap(), "Done");
    assert_eq!(done.accessible_value().unwrap(), "100");
    // The text size grows the tiles, not the bar.
    ui.global::<Theme>().set_text_scale(2.0);
    assert_eq!(ui.get_bar(), 6.0);
    assert!(ui.get_tile_1() > 100.0);
}

#[test]
fn bar_reports_the_new_value_at_once_while_it_moves() {
    let ui = probe();
    ui.set_progress(0.5);
    let bar = find(&ui, AccessibleRole::ProgressIndicator, "");
    assert_eq!(bar.accessible_value().unwrap(), "50");
    assert_eq!(ui.global::<Motion>().get_enter(), 200);
    ui.global::<Motion>().set_reduced(true);
    assert_eq!(ui.global::<Motion>().get_enter(), 0);
    i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(300));
}
