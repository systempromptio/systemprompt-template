//! The frame's ordering rules, which hold without a runtime: one primary,
//! at the trailing edge on a desktop and on top on a phone.

use super::parts::ordered;
use super::{FrameAction, FrameActionKind};
use crate::size_class::SizeClass;

fn kinds(actions: &[FrameAction]) -> Vec<FrameActionKind> {
    actions.iter().map(|a| a.kind).collect()
}

fn sample() -> Vec<FrameAction> {
    vec![
        FrameAction::new("once", "Allow once").kind(FrameActionKind::Primary),
        FrameAction::new("deny", "Deny").kind(FrameActionKind::Quiet),
        FrameAction::new("again", "Also primary").kind(FrameActionKind::Primary),
        FrameAction::new("always", "Always allow"),
    ]
}

#[test]
fn a_second_primary_reads_as_a_secondary() {
    let got = kinds(&ordered(sample(), SizeClass::Regular));
    assert_eq!(
        got.iter()
            .filter(|k| **k == FrameActionKind::Primary)
            .count(),
        1
    );
}

#[test]
fn the_primary_trails_on_a_desktop_and_leads_on_a_phone() {
    let desk = kinds(&ordered(sample(), SizeClass::Regular));
    assert_eq!(desk.first(), Some(&FrameActionKind::Quiet));
    assert_eq!(desk.last(), Some(&FrameActionKind::Primary));
    let phone = kinds(&ordered(sample(), SizeClass::Compact));
    assert_eq!(phone.first(), Some(&FrameActionKind::Primary));
}
