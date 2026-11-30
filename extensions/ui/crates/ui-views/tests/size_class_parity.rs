//! The components' size-class breakpoints equal core's screen size classes.

use systemprompt_harness::client::screen::size_class as core;
use systemprompt_ui_components::size_class::{COMPACT_BELOW, WIDE_FROM};

#[test]
fn breakpoints_match_core() {
    assert!((COMPACT_BELOW - core::COMPACT_BELOW).abs() < f32::EPSILON);
    assert!((WIDE_FROM - core::WIDE_FROM).abs() < f32::EPSILON);
}
