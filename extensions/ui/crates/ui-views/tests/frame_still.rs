// Stillness is structural (native bar N1): what a state change mounts is
// at full opacity on the very next frame, with no entrance fade. Each
// change here is caused by input, the only kind Rune would animate.

use systemprompt_ui_views::components::glyphs as kit_glyphs;
use systemprompt_ui_views::components::theme::rune::{ElementInfo, Runtime};
use systemprompt_ui_views::frame::Destination;

use crate::common::{BRAND, DESKTOP, Host, Run, frame_view, run};

fn shown(rt: &Runtime<Host>, pick: impl Fn(&ElementInfo) -> bool) -> Vec<ElementInfo> {
    rt.elements()
        .into_iter()
        .filter(|e| !e.exiting && pick(e))
        .collect()
}

fn assert_landed(rt: &Runtime<Host>, what: &str, pick: impl Fn(&ElementInfo) -> bool) {
    let mounted = shown(rt, pick);
    assert!(!mounted.is_empty(), "{what} did not mount");
    for e in mounted {
        assert!(
            e.opacity > 0.999 && !e.moving,
            "{what}: {:?} is fading in (opacity {})",
            e.key,
            e.opacity
        );
    }
}

#[test]
fn a_new_sidebar_row_lands_at_once() {
    let mut rt = run(Host::new(BRAND, false), frame_view, DESKTOP);
    let before = shown(&rt, |e| e.role == "option").len();
    Run::tap(&mut rt, "expander");
    rt.frame(1.0 / 60.0);
    assert!(
        shown(&rt, |e| e.role == "option").len() > before,
        "no child row"
    );
    assert_landed(&rt, "session rows", |e| e.role == "option");
}

#[test]
fn a_new_destination_lands_at_once() {
    let mut host = Host::new(BRAND, false);
    host.arrives_on_open = Some(Destination {
        id: "inbox".to_owned(),
        label: "Inbox".to_owned(),
        icon: &kit_glyphs::INBOX,
        count: None,
        selected: false,
        unavailable: None,
    });
    let mut rt = run(host, frame_view, DESKTOP);
    Run::tap(&mut rt, "destination-settings");
    rt.frame(1.0 / 60.0);
    assert_landed(&rt, "the new destination", |e| {
        e.path.contains("destination-inbox")
    });
}

#[test]
fn the_session_header_lands_at_once() {
    let host = Host::new(BRAND, false);
    let key = format!("session-{}", host.ids[1].as_str());
    let mut rt = run(host, frame_view, DESKTOP);
    Run::tap(&mut rt, &key);
    rt.frame(1.0 / 60.0);
    assert_landed(&rt, "the session header", |e| {
        e.path.contains("session-header")
    });
}
