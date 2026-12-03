use systemprompt_ui_components::list_row::ListRow;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::rune::{Cx, El, Key, col, text};
use systemprompt_ui_components::typography::TextRole;

use crate::{click, element, focused, inside, key, runtime, scheme_tokens};

const LONG: &str = "A release note title long enough to run well past a phone's width";

#[derive(Default)]
struct State {
    pressed: u32,
}

fn view(_: &State, cx: &mut Cx<State>) -> El {
    let t = scheme_tokens(cx);
    col()
        .key("list")
        .w_full()
        .role("listbox")
        .label("Sessions")
        .child(
            ListRow::new("first", "First")
                .on_press_focus(|s: &mut State| s.pressed += 1)
                .build(t),
        )
        .child(
            ListRow::new("long", LONG)
                .subtitle("2 hours ago")
                .tall()
                .meta("12 MB")
                .trailing(text("T").key("trail"))
                .size_class(SizeClass::Compact)
                .on_press_focus(|s: &mut State| s.pressed += 10)
                .build(t),
        )
}

#[test]
fn a_long_title_truncates_and_keeps_the_trailing_parts_in_the_row() {
    let rt = runtime(State::default(), view);
    inside(&rt, "list", &["first", "long"]);
    inside(&rt, "long", &["subtitle", "meta", "trail"]);
    let row = element(&rt, "long").rect;
    let title = rt
        .elements()
        .into_iter()
        .rfind(|e| e.key.as_deref() == Some("title"))
        .map_or_else(|| panic!("no title in the long row"), |e| e.rect);
    assert!(
        title[0] + title[2] <= row[0] + row[2],
        "the title leaves the row"
    );
    let meta = element(&rt, "meta").rect;
    assert!(
        title[0] + title[2] <= meta[0],
        "the title runs under the meta"
    );
}

#[test]
fn a_compact_row_sets_its_subtitle_in_the_compact_meta_step() {
    let rt = runtime(State::default(), view);
    let t = crate::scheme_tokens_static();
    let size = TextRole::Meta.style(t, SizeClass::Compact).size;
    let sub = element(&rt, "subtitle").rect[3];
    assert!(sub >= size, "{sub} under the compact step {size}");
}

#[test]
fn a_press_acts_and_moves_keyboard_focus_to_the_row() {
    let mut rt = runtime(State::default(), view);
    click(&mut rt, "long");
    assert_eq!(rt.state.pressed, 10);
    assert_eq!(focused(&rt).as_deref(), Some("long"));
    key(&mut rt, Key::Enter);
    assert_eq!(rt.state.pressed, 20, "Enter presses the focused row");
}
