// A destination the instance does not admit stays in the sidebar's foot,
// muted and not pressable, and says why (native bar N11).

use systemprompt_ui_views::frame::{FrameIntent, SizeClass};

use crate::common::{BRAND, DESKTOP, Host, PHONE, Run, find, matrix, run, sidebar_view};

#[test]
fn an_unadmitted_destination_is_present_muted_and_says_why() {
    for (brand, dark) in matrix() {
        let host = Host::new(brand, dark);
        let faint = host.tokens().kit.c.text_faint;
        let rt = run(host, sidebar_view, DESKTOP);
        let drive = find(&rt, "destination-drive");
        assert!(drive.description.as_deref().is_some_and(|d| d.contains("administrator")));
        assert!(drive.help.as_deref().is_some_and(|h| h.starts_with("Drive: ")));
        assert!(!drive.focusable, "skipped by the focus group");
        assert!(!drive.item_selected);
        assert_eq!(
            find(&rt, "destination-drive/label").text_color,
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
fn the_palette_lists_only_admitted_destinations() {
    let host = Host::new(BRAND, false);
    let ids: Vec<String> = systemprompt_ui_views::frame::destination_entries(&host.destinations)
        .into_iter()
        .map(|e| e.id)
        .collect();
    assert!(!ids.iter().any(|id| id.ends_with(":drive")), "{ids:?}");
    assert!(ids.iter().any(|id| id.ends_with(":approvals")), "{ids:?}");
}
