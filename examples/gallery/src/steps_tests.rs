//! StepFlow and WizardSteps: one step leads, a fault stays at its step, the change is read
//! out once, and the list stands upright where there is little width.

use crate::{Lang, StepsPlainProbe, StepsProbe, Theme};
use i_slint_backend_testing::{mock_elapsed_time, AccessibleRole, ElementHandle, ElementQuery};
use slint::ComponentHandle;
use std::time::Duration;

fn probe(width: f32) -> StepsProbe {
    i_slint_backend_testing::init_no_event_loop();
    let ui = StepsProbe::new().unwrap();
    ui.global::<Lang>().set_english(true);
    ui.window().set_size(slint::LogicalSize::new(width, 900.));
    ui.show().unwrap();
    mock_elapsed_time(Duration::from_millis(20));
    ui
}

/// The query returns a step once for every element folded into its root.
fn steps(ui: &impl ComponentHandle) -> Vec<ElementHandle> {
    let mut out: Vec<ElementHandle> = Vec::new();
    for e in ElementQuery::from_root(ui).match_descendants().match_accessible_role(AccessibleRole::ListItem).find_all() {
        if out.iter().all(|o| o.accessible_label() != e.accessible_label()) {
            out.push(e);
        }
    }
    out
}

fn labels(ui: &StepsProbe) -> Vec<String> {
    steps(ui).iter().map(|s| s.accessible_label().unwrap().to_string()).collect()
}

/// What the live region says.
fn said(ui: &StepsProbe) -> String {
    let live = ElementQuery::from_root(ui)
        .match_descendants()
        .match_accessible_role(AccessibleRole::Text)
        .match_predicate(|e| e.accessible_live_region().is_some_and(|l| l != i_slint_backend_testing::AccessibleLiveness::Off))
        .find_first()
        .expect("no live region");
    live.accessible_label().unwrap_or_default().to_string()
}

#[test]
fn every_step_says_where_it_stands() {
    let ui = probe(900.);
    assert_eq!(labels(&ui), ["Step 1, done: Download", "Step 2, current: Check", "Step 3, next: Close the app", "Step 4, locked: Install", "Step 5, not yet: Open again"]);
    let notes: Vec<_> = steps(&ui).iter().map(|s| s.accessible_description().unwrap_or_default().to_string()).collect();
    assert_eq!(notes, ["48 MB", "Paused at 42%, nothing done is lost", "", "Waiting for the app to close", ""]);
    ui.set_current(5);
    mock_elapsed_time(Duration::from_millis(20));
    assert!(labels(&ui).iter().all(|l| l.contains(", done: ")), "{:?}", labels(&ui));
}

#[test]
fn a_fault_stays_at_its_step_and_is_read_once() {
    let ui = probe(900.);
    assert_eq!(said(&ui), "", "nothing is read before anything happens");
    ui.set_progress(0.5);
    mock_elapsed_time(Duration::from_millis(20));
    assert_eq!(said(&ui), "", "progress is not read out");
    ui.set_fault(true);
    mock_elapsed_time(Duration::from_millis(20));
    assert_eq!(labels(&ui)[1], "Step 2, failed: Check");
    assert_eq!(labels(&ui)[0], "Step 1, done: Download");
    assert_eq!(said(&ui), "Step 2 of 5 failed, Check. Connection lost at 50%, nothing done is lost");
}

#[test]
fn a_step_that_finishes_hands_over_and_waits_for_the_user() {
    let ui = probe(900.);
    ui.set_progress(0.97);
    ui.set_running(true);
    for _ in 0..8 {
        mock_elapsed_time(Duration::from_millis(50));
    }
    assert_eq!((ui.get_current(), ui.get_running()), (2, false));
    assert_eq!(said(&ui), "Step 3 of 5, Close the app. Save your work first");
}

#[test]
fn a_wide_list_lies_in_a_row_of_equal_steps() {
    let ui = probe(900.);
    let row = steps(&ui);
    assert!(row.windows(2).all(|w| w[1].absolute_position().y == w[0].absolute_position().y));
    assert!(row.windows(2).all(|w| (w[1].size().width - w[0].size().width).abs() < 0.5));
}

/// The width of a phone, at the usual and at twice the text size.
#[test]
fn little_width_stands_the_list_upright() {
    let ui = probe(360.);
    for scale in [1., 2.] {
        ui.global::<Theme>().set_text_scale(scale);
        mock_elapsed_time(Duration::from_millis(20));
        let column = steps(&ui);
        assert_eq!(column.len(), 5);
        for w in column.windows(2) {
            let foot = w[0].absolute_position().y + w[0].size().height;
            assert!(w[1].absolute_position().y >= foot - 0.5, "steps lie over each other at text size {scale}");
        }
        assert!(column.iter().all(|s| s.absolute_position().x + s.size().width <= 360.), "wider than a phone at text size {scale}");
    }
}

/// Straight in a window that takes its size from it, with nothing around that sets a width.
#[test]
fn a_window_can_be_as_wide_as_the_list_wants() {
    i_slint_backend_testing::init_no_event_loop();
    let ui = StepsPlainProbe::new().unwrap();
    ui.show().unwrap();
    let row = steps(&ui);
    assert_eq!(row.len(), 3);
    assert_eq!(row[0].absolute_position().y, row[2].absolute_position().y);
}

/// What an app puts below the list stands below it, side by side and upright.
#[test]
fn the_list_takes_its_own_height() {
    i_slint_backend_testing::init_no_event_loop();
    let ui = StepsPlainProbe::new().unwrap();
    ui.show().unwrap();
    for (width, least) in [(900., 90.), (360., 190.)] {
        ui.window().set_size(slint::LogicalSize::new(width, 900.));
        mock_elapsed_time(Duration::from_millis(20));
        let last = steps(&ui).pop().unwrap();
        let end = last.absolute_position().y + last.size().height - 16.;
        assert!(ui.get_flow_height() >= least, "{width}: {} high", ui.get_flow_height());
        assert!(ui.get_below() >= end, "{width}: the next part begins at {}, the steps end at {end}", ui.get_below());
    }
}

#[test]
fn the_page_does_not_jump_when_a_note_grows() {
    let ui = probe(1000.);
    let before = ui.get_demo_height();
    ui.set_fault(true);
    mock_elapsed_time(Duration::from_millis(20));
    assert_eq!(ui.get_demo_height(), before);
}

#[test]
fn the_line_of_a_wizard_can_carry_progress_and_a_word() {
    let ui = probe(900.);
    let bar = ElementQuery::from_root(&ui).match_descendants().match_accessible_role(AccessibleRole::ProgressIndicator).find_first().unwrap();
    assert_eq!(bar.accessible_label().unwrap(), "Step 2 of 5");
    assert_eq!(bar.accessible_value().unwrap(), "Check");
}
