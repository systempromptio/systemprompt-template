// The last run's failure is a quiet chip beside the title: no edge, the
// danger tint, its words in its tooltip; where the centre is tight the chip
// gives way to the dot and the title keeps its words.

use systemprompt_ui_screens::session_header::HeaderState;
use systemprompt_ui_views::components::theme::rune::Runtime;

use crate::common::{BRAND, Host, find, header_view, run};

const TITLE: &str = "harness walk";

fn failed(width: f32) -> (Runtime<Host>, String) {
    let mut host = Host::new(BRAND, false);
    let key = format!("header-title-{}", host.ids[0].as_str());
    host.selected = Some(0);
    let mut state = host.ready(0);
    if let HeaderState::Ready(header) = &mut state {
        header.title = Some(TITLE.to_owned());
        header.failed = true;
    }
    host.header = Some(state);
    (run(host, header_view, (width, 800.0)), key)
}

#[test]
fn the_failure_chip_is_quiet_and_names_itself() {
    let (rt, _) = failed(1280.0);
    let chip = find(&rt, "run-failed");
    assert_eq!(chip.label.as_deref(), Some("Last run failed"));
    assert_eq!(chip.help.as_deref(), Some("Last run failed"));
    assert!(
        chip.border_color.is_none(),
        "the chip has an edge: {chip:?}"
    );
}

#[test]
fn a_tight_centre_cuts_the_chip_before_the_title() {
    for width in [1280.0, 420.0, 320.0] {
        let (rt, key) = failed(width);
        let title = find(&rt, &key);
        assert!(
            !title.text_cut,
            "at {width} the title is cut: {:?}",
            title.rect
        );
        let chip = find(&rt, "run-failed");
        assert!(chip.rect[2] > 0.0, "at {width} the chip's dot is gone");
    }
}
