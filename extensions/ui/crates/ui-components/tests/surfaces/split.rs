use systemprompt_ui_components::split::{PaneState, SplitPane};
use systemprompt_ui_components::theme::rune::{Cx, El, text};

use crate::{element, runtime, tokens};

struct State {
    sidebar: PaneState,
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let t = tokens(cx);
    SplitPane::new("split", text("Transcript").key("main"))
        .sidebar(
            &s.sidebar,
            |s: &mut State| &mut s.sidebar,
            text("Sessions").key("side"),
        )
        .build(t)
}

#[test]
fn the_sidebar_sits_beside_the_main_pane_at_its_width() {
    let rt = runtime(
        State {
            sidebar: PaneState::new(240.0),
        },
        view,
    );
    let side = element(&rt, "side").rect;
    let main = element(&rt, "main").rect;
    assert!(side[0] < main[0], "the sidebar is left of the main pane");
    assert!(
        main[0] >= 240.0 - 1.0,
        "the main pane starts past the sidebar: {main:?}"
    );
}
