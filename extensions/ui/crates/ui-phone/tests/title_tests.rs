// One bar owns the page's title: a remote page draws no second title and no
// inner Back, a pushed page shows Back and a root the drawer toggle, and a
// long title is cut to the bar.

use systemprompt_ui_phone::model::ListPhase;
use systemprompt_ui_phone::state::remote::RemoteScreen;
use systemprompt_ui_phone::view::{BACK_KEY, CONNECTION_DOT_KEY, PAGE_TITLE_KEY, TOGGLE_KEY};
use systemprompt_ui_phone::{PhoneState, Screen};

use systemprompt_ui_sections::conversation::ConversationIntent;

use crate::scenes;
use crate::support::{COMPACT, find, has, run, settle, signed_in, tap};
use systemprompt_ui_phone::components::theme::rune::Runtime;

fn shown(rt: &Runtime<PhoneState>, words: &str) -> usize {
    rt.elements()
        .into_iter()
        .filter(|e| !e.exiting && e.text.as_deref() == Some(words))
        .count()
}

#[test]
fn remote_control_is_titled_once_by_the_bar() {
    let rt = run(scenes::remote(), COMPACT, false);
    assert_eq!(
        find(&rt, PAGE_TITLE_KEY).text.as_deref(),
        Some("Remote control")
    );
    assert_eq!(
        shown(&rt, "Remote control"),
        1,
        "no second title in the page"
    );
    assert!(!has(&rt, "remote-head") && !has(&rt, "remote-back"));
    assert!(has(&rt, TOGGLE_KEY) && !has(&rt, BACK_KEY));
}

#[test]
fn pairing_is_titled_once_and_the_bars_back_returns_to_the_desktops() {
    let mut rt = run(scenes::remote_pair(), COMPACT, false);
    assert_eq!(
        find(&rt, PAGE_TITLE_KEY).text.as_deref(),
        Some("Pair a desktop")
    );
    assert_eq!(shown(&rt, "Pair a desktop"), 1);
    assert!(!has(&rt, "remote-back"), "the page has no Back of its own");
    assert!(has(&rt, BACK_KEY) && !has(&rt, TOGGLE_KEY));
    tap(&mut rt, BACK_KEY);
    settle(&mut rt);
    assert_eq!(rt.state.remote.screen, RemoteScreen::Desktops);
    assert_eq!(rt.state.routes.top(), &Screen::Remote);
    assert!(has(&rt, TOGGLE_KEY) && !has(&rt, BACK_KEY));
}

#[test]
fn a_long_title_is_cut_to_the_bar() {
    let (mut state, _) = signed_in(COMPACT);
    state.routes.reset(Screen::Documents);
    state.routes.push(Screen::Document("d1".to_owned()));
    state.document.phase = ListPhase::Content;
    state.document.name =
        "Quarterly platform reliability review and the follow-up actions for every team".to_owned();
    let rt = run(state, COMPACT, false);
    let title = find(&rt, PAGE_TITLE_KEY).rect;
    let back = find(&rt, BACK_KEY).rect;
    let dot = find(&rt, CONNECTION_DOT_KEY).rect;
    assert!(
        title[0] >= back[0] + back[2] - 0.5,
        "{title:?} after {back:?}"
    );
    assert!(
        title[0] + title[2] <= dot[0] + 0.5,
        "{title:?} before {dot:?}"
    );
    assert!(
        title[3] < find(&rt, BACK_KEY).rect[3] + 0.5,
        "one line: {title:?}"
    );
}

#[test]
fn a_conversation_is_a_pushed_page_titled_by_its_agent() {
    let mut rt = run(scenes::home(), COMPACT, false);
    rt.update(|s, _| {
        s.conversation_intent(ConversationIntent::StartWith("writer".to_owned()));
    });
    settle(&mut rt);
    assert_eq!(find(&rt, PAGE_TITLE_KEY).text.as_deref(), Some("writer"));
    assert!(has(&rt, BACK_KEY) && !has(&rt, TOGGLE_KEY));
}
