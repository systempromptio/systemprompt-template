// A destination the instance does not admit stays in the sidebar's foot,
// muted and not pressable, and says why (native bar N11).

use systemprompt_ui_screens::destinations::{
    DestinationAdmission, DestinationsModel, ExtensionDestination, NotAdmittedReason,
};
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
            DestinationAdmission::NotAdmitted(NotAdmittedReason::HarnessWithheld)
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
