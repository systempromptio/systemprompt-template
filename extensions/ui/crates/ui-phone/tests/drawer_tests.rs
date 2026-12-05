// The drawer: New chat first, the search that narrows the sessions, the
// sessions grouped Today, Yesterday and Earlier, every admitted destination,
// and the account line with Settings, all clear of the system's insets.

use systemprompt_ui_phone::components::theme::rune::{Haptic, TextEdit};
use systemprompt_ui_phone::{Destination, Intent, Screen};
use systemprompt_ui_sections::conversation::model::{Day, SessionRow};
use systemprompt_ui_views::settings::SettingsSection;

use crate::scenes;
use crate::support::{
    COMPACT, context, find, has, run, session_row, settle, signed_in, tap, with_sessions, words,
};

fn session(n: u8, title: &str, hours: i64) -> SessionRow {
    session_row(n, title, "builder", hours * 60)
}

#[test]
fn sessions_group_by_day_newest_first() {
    let (mut state, _) = signed_in(COMPACT);
    with_sessions(
        &mut state,
        vec![
            session(4, "This morning", 1),
            session(5, "Last night", 12),
            session(6, "Two days back", 50),
            session(7, "Three weeks back", 24 * 21),
        ],
    );
    let groups = state.conversation.sessions.grouped("");
    let days: Vec<(Day, usize)> = groups
        .iter()
        .map(|(day, rows)| (*day, rows.len()))
        .collect();
    assert_eq!(
        days,
        vec![(Day::Today, 1), (Day::Yesterday, 1), (Day::Earlier, 2)]
    );
    state.drawer.open();
    let mut rt = run(state, COMPACT, false);
    settle(&mut rt);
    let top = |key: &str| find(&rt, key).rect[1];
    assert!(top("day-today") < top(&format!("session-{}", context(4))));
    assert!(top(&format!("session-{}", context(4))) < top("day-yesterday"));
    assert!(top("day-yesterday") < top("day-earlier"));
    assert!(top("day-earlier") < top(&format!("session-{}", context(6))));
}

#[test]
fn the_search_narrows_the_sessions_by_title_or_agent_and_says_when_none_match() {
    let (mut state, _) = signed_in(COMPACT);
    with_sessions(
        &mut state,
        vec![session(1, "Fix the build", 1), session(2, "Write docs", 2)],
    );
    let list = &state.conversation.sessions;
    assert_eq!(list.matching("  ").len(), 2, "no query keeps all");
    assert_eq!(list.matching("DOCS").len(), 1);
    assert_eq!(list.matching("builder").len(), 2, "the agent matches");
    assert_eq!(list.matching("zzz").len(), 0);

    let mut rt = run(scenes::drawer_search(), COMPACT, false);
    settle(&mut rt);
    assert!(has(&rt, &format!("session-{}", context(4))));
    assert!(!has(&rt, &format!("session-{}", context(3))));
    rt.update(|s, _| s.conversation.search = TextEdit::new("zzz"));
    rt.frame(1.0 / 60.0);
    assert!(words(&rt).contains("No conversation matches."));
    assert!(has(&rt, "nav-approvals"), "the destinations stay");
}

#[test]
fn the_drawer_lists_new_chat_search_sessions_the_sections_then_the_account() {
    let mut rt = run(scenes::drawer(), COMPACT, false);
    settle(&mut rt);
    let order = [
        "new-chat",
        "session-search",
        "sessions",
        "nav-sections",
        "nav-approvals",
        "nav-runs",
        "nav-documents",
        "account",
    ];
    let tops: Vec<f32> = order.iter().map(|key| find(&rt, key).rect[1]).collect();
    assert!(tops.windows(2).all(|pair| pair[0] < pair[1]), "{tops:?}");
    // Two destinations share a line of the sections group.
    let (first, second) = (find(&rt, "nav-approvals").rect, find(&rt, "nav-inbox").rect);
    assert!((first[1] - second[1]).abs() < 1.0, "{first:?} {second:?}");
    assert!(first[0] + first[2] <= second[0] + 1.0, "side by side");
    let sessions = find(&rt, "sessions").rect;
    let sections = find(&rt, "nav-sections").rect;
    assert!(
        sessions[3] > sections[3],
        "the sessions keep more of the drawer than the sections: {sessions:?} {sections:?}"
    );
    let account = find(&rt, "account").rect;
    let settings = find(&rt, "nav-preferences").rect;
    assert!(
        settings[0] > account[0] + account[2] - 1.0,
        "Settings ends the account line"
    );
    assert!(
        (settings[1] + settings[3] / 2.0 - account[1] - account[3] / 2.0).abs() < 1.0,
        "on the same line"
    );
}

#[test]
fn the_drawer_keeps_the_top_and_bottom_insets_clear() {
    let mut rt = run(scenes::drawer(), COMPACT, false);
    rt.set_safe_area([62.0, 0.0, 34.0, 0.0]);
    settle(&mut rt);
    let first = find(&rt, "new-chat").rect;
    assert!(
        first[1] >= 62.0,
        "New chat is under the status bar: {first:?}"
    );
    let account = find(&rt, "account").rect;
    assert!(
        account[1] + account[3] <= COMPACT.1 - 34.0 + 0.5,
        "the account line is above the home indicator: {account:?}"
    );
}

#[test]
fn every_row_is_a_touch_target_that_ticks_and_the_current_one_is_selected() {
    let mut rt = run(scenes::drawer(), COMPACT, false);
    settle(&mut rt);
    for key in [
        "new-chat",
        "nav-approvals",
        "nav-remote",
        "account",
        "nav-preferences",
    ] {
        let rect = find(&rt, key).rect;
        assert!(rect[3] >= 44.0, "{key} is {} tall", rect[3]);
    }
    let field = find(&rt, "session-search-field").rect;
    assert!(field[3] >= 44.0, "the search field is {} tall", field[3]);
    rt.take_haptics();
    tap(&mut rt, "nav-remote");
    assert_eq!(rt.state.routes.root(), &Screen::Remote);
    assert!(rt.take_haptics().contains(&Haptic::Selection));
    rt.update(|s, _| s.drawer.open());
    settle(&mut rt);
    rt.take_haptics();
    tap(&mut rt, "new-chat");
    assert_eq!(rt.state.routes.top(), &Screen::Home);
    assert!(rt.take_haptics().contains(&Haptic::Selection));
    assert!(rt.state.sent.contains(&Intent::Refresh(Screen::Home)));
}

#[test]
fn the_account_line_opens_the_account_page_and_settings_opens_settings() {
    let mut rt = run(scenes::drawer(), COMPACT, false);
    settle(&mut rt);
    let label = find(&rt, "account").label.unwrap_or_default();
    assert!(label.contains("Ada") && label.contains("Acme") && label.contains("Synced"));
    tap(&mut rt, "account");
    settle(&mut rt);
    assert_eq!(rt.state.routes.root(), &Screen::Preferences);
    assert_eq!(
        rt.state.routes.top(),
        &Screen::Setting(SettingsSection::Account)
    );
    rt.update(|s, _| s.drawer.open());
    settle(&mut rt);
    tap(&mut rt, Destination::Preferences.key());
    settle(&mut rt);
    assert_eq!(rt.state.routes.top(), &Screen::Preferences);
    assert!(!rt.state.drawer.is_open());
}
