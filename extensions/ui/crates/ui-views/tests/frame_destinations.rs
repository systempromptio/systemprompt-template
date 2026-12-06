// A destination the instance does not admit stays in the sidebar's foot,
// muted and not pressable, and says why (native bar N11).

use systemprompt_ui_screens::destinations::{
    DestinationAdmission, DestinationsModel, ExtensionDestination, NotAdmittedReason,
};
use systemprompt_ui_views::components::theme::rune::Runtime;
use systemprompt_ui_views::frame::{FrameIntent, SizeClass, admission_reason};

use crate::common::{BRAND, DESKTOP, Host, PHONE, Run, find, matrix, run, sidebar_view};

#[test]
fn an_unadmitted_destination_is_present_muted_and_says_why() {
    for (brand, dark) in matrix() {
        let host = Host::new(brand, dark);
        let faint = host.tokens().kit.c.text_faint;
        let rt = run(host, sidebar_view, DESKTOP);
        let drive = find(&rt, "destination-drive");
        assert!(
            drive
                .description
                .as_deref()
                .is_some_and(|d| d.contains("administrator"))
        );
        assert!(
            drive
                .help
                .as_deref()
                .is_some_and(|h| h.starts_with("Drive: "))
        );
        assert!(!drive.focusable, "skipped by the focus group");
        assert!(!drive.item_selected);
        assert_eq!(
            crate::common::at(&rt, "destination-drive/label").text_color,
            Some(faint)
        );
        assert!(
            crate::common::has(&rt, "destination-settings"),
            "admitted ones are unchanged"
        );
    }
}

#[test]
fn an_unadmitted_destination_takes_no_press() {
    for (size, window) in [(SizeClass::Regular, DESKTOP), (SizeClass::Compact, PHONE)] {
        let mut host = Host::new(BRAND, false);
        host.size = size;
        let mut rt = run(host, sidebar_view, window);
        Run::tap(&mut rt, "destination-drive");
        rt.frame(0.0);
        rt.update(|host, _| {
            assert!(
                !host
                    .intents
                    .iter()
                    .any(|i| matches!(i, FrameIntent::OpenDestination(_))),
                "{size:?}: {:?}",
                host.intents
            );
        });
    }
}

#[test]
fn the_palette_lists_a_refused_destination_with_its_reason() {
    let host = Host::new(BRAND, false);
    let entries = systemprompt_ui_views::frame::destination_entries(&host.destinations);
    let of = |suffix: &str| entries.iter().find(|e| e.id.ends_with(suffix));
    assert!(
        of(":drive").is_some_and(|e| e
            .unavailable
            .as_deref()
            .is_some_and(|w| w.contains("administrator"))),
        "{entries:?}"
    );
    assert!(
        of(":approvals").is_some_and(|e| e.unavailable.is_none()),
        "{entries:?}"
    );
}

#[test]
fn an_extension_destination_says_why_only_when_the_instance_refuses_it() {
    let model = DestinationsModel::from_fn(|destination| match destination {
        ExtensionDestination::Drive => {
            DestinationAdmission::NotAdmitted(NotAdmittedReason::ExtensionNotAdmitted)
        },
        ExtensionDestination::Brain => {
            DestinationAdmission::NotAdmitted(NotAdmittedReason::HostWithheld)
        },
        ExtensionDestination::Governance => DestinationAdmission::Unstated,
    });
    let why = |destination| admission_reason(model.admission(destination));
    assert!(
        why(ExtensionDestination::Drive).is_some_and(|w| w.contains("administrator")),
        "an extension the instance does not admit says why"
    );
    assert!(
        why(ExtensionDestination::Brain).is_some_and(|w| w.contains("does not serve this app")),
        "an instance with no harness host says so"
    );
    assert_eq!(
        why(ExtensionDestination::Governance),
        None,
        "unstated stays enabled"
    );
    assert_eq!(admission_reason(DestinationAdmission::Admitted), None);
    for entry in DestinationsModel::unstated().entries {
        assert!(entry.admission.opens());
        assert_eq!(admission_reason(entry.admission), None);
    }
}

fn row(id: &str, label: &str, selected: bool) -> systemprompt_ui_views::frame::Destination {
    systemprompt_ui_views::frame::Destination {
        id: id.to_owned(),
        label: label.to_owned(),
        icon: &systemprompt_ui_views::components::glyphs::INBOX,
        count: None,
        selected,
        unavailable: None,
    }
}

fn drawn(rows: Vec<systemprompt_ui_views::frame::Destination>, dark: bool) -> Runtime<Host> {
    let mut host = Host::new(BRAND, dark);
    host.destinations = rows;
    run(host, sidebar_view, DESKTOP)
}

fn top(rt: &Runtime<Host>, id: &str) -> f32 {
    find(rt, &format!("destination-{id}")).rect[1]
}

// The window's rows are the caller's, in the caller's order: Scheduled, then
// Drive, then Brain last where the instance offers it.
#[test]
fn the_rows_keep_the_callers_order_scheduled_then_drive_then_brain() {
    for dark in [false, true] {
        let rt = drawn(
            vec![
                row("scheduled", "Scheduled", false),
                row("drive", "Drive", false),
                row("brain", "Brain", false),
            ],
            dark,
        );
        let (scheduled, drive, brain) =
            (top(&rt, "scheduled"), top(&rt, "drive"), top(&rt, "brain"));
        assert!(
            scheduled < drive && drive < brain,
            "{scheduled} {drive} {brain}"
        );
    }
}

#[test]
fn brain_is_a_row_only_when_the_instance_offers_it() {
    for dark in [false, true] {
        let without = drawn(
            vec![
                row("scheduled", "Scheduled", false),
                row("drive", "Drive", false),
            ],
            dark,
        );
        assert!(crate::common::has(&without, "destination-drive"));
        assert!(!crate::common::has(&without, "destination-brain"));
        let offered = drawn(
            vec![
                row("scheduled", "Scheduled", false),
                row("drive", "Drive", false),
                row("brain", "Brain", false),
            ],
            dark,
        );
        assert!(crate::common::has(&offered, "destination-brain"));
        assert!(top(&offered, "brain") > top(&offered, "drive"));
    }
}

#[test]
fn the_routed_destination_is_the_one_row_highlighted_and_the_highlight_follows() {
    let ids = ["scheduled", "drive", "brain"];
    for routed in ids {
        let rows = ids
            .iter()
            .map(|id| row(id, id, *id == routed))
            .collect::<Vec<_>>();
        let rt = drawn(rows, false);
        for id in ids {
            assert_eq!(
                find(&rt, &format!("destination-{id}")).item_selected,
                id == routed,
                "{id} while {routed} is routed"
            );
        }
    }
    let rt = drawn(ids.iter().map(|id| row(id, id, false)).collect(), false);
    for id in ids {
        assert!(
            !find(&rt, &format!("destination-{id}")).item_selected,
            "{id}"
        );
    }
}
