//! Where a pick lands in the pane and where the index scrolls the loaded page.

use systemprompt_ui_views::drive::workspace::DocHeading;
use systemprompt_ui_views::transcript::RowRef;

use super::go_to;
use super::marks::{holds, placed};
use super::marks_tests::{app, loaded, runs};
use crate::platform::webview::driver::PaneHost;
use crate::platform::webview::fake::RecordingDriver;
use crate::platform::webview::report::PickRect;

#[test]
fn a_pick_is_cut_to_the_pane_and_one_outside_it_places_nothing() {
    let tall = PickRect {
        left: 10,
        top: -40,
        width: 100,
        height: 900,
    };
    let cut = placed([100.0, 50.0, 800.0, 600.0], tall).map(|a| (a.x, a.y, a.w, a.h));
    assert_eq!(cut, Some((110.0, 50.0, 100.0, 600.0)));
    let away = PickRect {
        left: 2000,
        top: 20,
        width: 10,
        height: 10,
    };
    assert!(placed([100.0, 50.0, 800.0, 600.0], away).is_none());
    assert!(holds("Acme renewal is due", "renewal\n is"));
    assert!(!holds("Acme renewal is due", "renewals"));
    assert!(holds("A long line cut\u{2026}", "words past the cut"));
}

#[test]
fn the_index_goes_to_a_heading_in_the_pane_once_the_page_has_loaded() {
    let mut app = app();
    let heading = |text: &str, paragraph: usize| DocHeading {
        id: RowRef(paragraph.to_string()),
        paragraph,
        level: 2,
        text: text.to_owned(),
    };
    let outline = [
        heading("Summary", 0),
        heading("Annex", 1),
        heading("Summary", 2),
    ];
    assert!(go_to(&mut app, &outline, 2));
    let mut host = PaneHost::new(RecordingDriver::default());
    loaded(&mut app, &mut host);
    let to = runs(&host)
        .into_iter()
        .find(|s| s.contains("scrollIntoView"))
        .unwrap_or_default();
    assert!(to.contains(r#"const wanted = "Summary";"#) && to.contains("const nth = 1;"));
    app.drive.open = None;
    assert!(!go_to(&mut app, &outline, 0));
}
