//! The device seams that need no layer: the document the web pane loads
//! and the page it follows, the picked file's guard, the copied text the
//! shell takes, and the codes of the phone's haptics.

use systemprompt_ui_phone::HapticKind;
use systemprompt_ui_phone::state::drive_device::PagePane;

use crate::haptics;
use crate::pane::{DEFAULT_POLICY, Pane, PaneView, document};

const META: &str = r#"<meta http-equiv="Content-Security-Policy" content=""#;
const FRAME: [f32; 4] = [0.0, 120.0, 393.0, 600.0];

const fn page(html: &str, covered: bool) -> PagePane<'_> {
    PagePane {
        html,
        policy: None,
        covered,
    }
}

#[test]
fn the_policy_stands_in_the_head_ahead_of_everything_that_loads() {
    let whole = document(
        "<!DOCTYPE html>\n<!-- made by the instance -->\n<html lang=\"en\"><HEAD><title>t</title></head></html>",
        Some("default-src 'none'; img-src \"data:\""),
    );
    let head = whole.find("<HEAD>").expect("the head is kept") + "<HEAD>".len();
    assert!(whole[head..].starts_with(META), "{whole}");
    assert!(
        whole.starts_with("<!DOCTYPE html>"),
        "the doctype stays first"
    );
    assert!(
        whole.contains("img-src &quot;data:&quot;\">"),
        "the policy is one attribute: {whole}"
    );
    assert!(whole.contains("width=device-width"));
}

#[test]
fn a_page_with_no_head_gets_the_policy_before_its_first_element() {
    let bare = document("<p>Customer brief</p>", None);
    assert!(bare.starts_with(META), "{bare}");
    assert!(bare.contains(DEFAULT_POLICY));
    assert!(bare.ends_with("<p>Customer brief</p>"));
    let early = document("<img src=\"https://a.example/x\"><head></head>", None);
    assert!(
        early.starts_with(META),
        "a late head is not the head: {early}"
    );
    let header = document("<header>Top</header>", None);
    assert!(header.starts_with(META), "a header is not a head: {header}");
    let open = document("<!-- never closed", None);
    assert!(open.starts_with(META), "{open}");
}

#[test]
fn the_pane_loads_a_page_once_and_hides_while_it_is_covered_or_undrawn() {
    let mut pane = Pane::default();
    let slot = Some((FRAME, 1.0));
    assert_eq!(pane.view(slot), PaneView::Absent);
    assert_eq!(pane.document(), None);

    pane.follow(Some(page("<p>one</p>", false)));
    assert_eq!(pane.view(None), PaneView::Hidden { document: 1 });
    let shown = PaneView::Shown {
        document: 1,
        frame: FRAME,
        opacity: 1.0,
    };
    assert_eq!(pane.view(slot), shown);
    pane.follow(Some(page("<p>one</p>", true)));
    assert_eq!(
        pane.view(slot),
        PaneView::Hidden { document: 1 },
        "the same page under a sheet keeps its number"
    );
    pane.follow(Some(page("<p>two</p>", false)));
    assert!(
        matches!(pane.view(slot), PaneView::Shown { document: 2, .. }),
        "another page is loaded"
    );
    assert!(
        pane.document()
            .is_some_and(|html| html.ends_with("<p>two</p>"))
    );
    pane.follow(None);
    assert_eq!(pane.view(slot), PaneView::Absent);
}

#[test]
fn the_selection_and_the_light_and_medium_taps_have_their_own_codes() {
    assert_eq!(haptics::phone_code(HapticKind::Select), haptics::SELECTION);
    assert_eq!(
        haptics::phone_code(HapticKind::Light),
        haptics::IMPACT_LIGHT
    );
    assert_eq!(
        haptics::phone_code(HapticKind::Medium),
        haptics::IMPACT_MEDIUM
    );
}

#[cfg(target_vendor = "apple")]
#[test]
fn a_picked_file_is_held_to_the_ceiling_and_needs_a_name() {
    use systemprompt_ui_phone::platform::{LARGEST_PICK, PickRefusal};

    use crate::bridge::Answer;
    use crate::files::{PICK_CLOSED, PICK_TOO_LARGE, ended, picked};

    let Answer::File(file) = picked(" notes.md ", "", b"# Notes") else {
        panic!("a small named file is handed over");
    };
    assert_eq!(file.name, "notes.md");
    assert_eq!(file.mime, "application/octet-stream");
    assert_eq!(file.bytes, b"# Notes");
    assert_eq!(
        picked("", "text/plain", b"x"),
        Answer::FileRefused(PickRefusal::Unread)
    );
    let large = vec![0u8; LARGEST_PICK + 1];
    assert_eq!(
        picked("film.mov", "video/quicktime", &large),
        Answer::FileRefused(PickRefusal::TooLarge)
    );
    assert_eq!(ended(PICK_CLOSED), Answer::FileClosed);
    assert_eq!(
        ended(PICK_TOO_LARGE),
        Answer::FileRefused(PickRefusal::TooLarge)
    );
    assert_eq!(ended(9), Answer::FileRefused(PickRefusal::Unread));
}

#[cfg(target_vendor = "apple")]
#[test]
fn copied_text_waits_for_the_shell_and_is_taken_once() {
    use systemprompt_ui_phone::DevicePlatform;

    let device = crate::phone::IosDevice::default();
    assert_eq!(device.take_copied(), None);
    assert!(device.copy_text("first"));
    assert!(device.copy_text("Version 0.87.0"));
    assert_eq!(device.take_copied().as_deref(), Some("Version 0.87.0"));
    assert_eq!(device.take_copied(), None);
    assert!(device.shows_pages());
}
