// Home is a new chat: the greeting leading what needs you and the recent
// sessions, the composer always docked at the foot (saying why when it cannot
// send), the first send and a recent row each pushing a conversation over
// home, and the agents the instance lists reaching the forms that wait on
// them.

use systemprompt_ui_phone::components::theme::rune::TextEdit;
use systemprompt_ui_phone::view::{BACK_KEY, TOGGLE_KEY};
use systemprompt_ui_phone::{Intent, Screen};

use crate::scenes;
use crate::support::{
    COMPACT, context, find, has, row_of, run, settle, signed_in, tap, with_agents,
};

#[test]
fn the_greeting_leads_what_needs_you_and_the_recents_and_the_composer_is_at_the_foot() {
    let rt = run(scenes::home(), COMPACT, false);
    let top = |key: &str| find(&rt, key).rect[1];
    assert!(top("greeting") < top("needs-you"));
    assert!(top("needs-you") < top("recents-heading"));
    assert!(top("recents-heading") < top("composer"));
    let dock = find(&rt, "composer-dock").rect;
    assert!(
        (dock[1] + dock[3] - COMPACT.1).abs() < 1.0,
        "the composer is docked at the foot: {dock:?}"
    );
    assert!(has(&rt, "home-mark"), "the brand mark heads the greeting");
}

#[test]
fn a_phone_with_nothing_listed_centres_the_greeting() {
    let rt = run(scenes::home_empty(), COMPACT, false);
    let greeting = find(&rt, "greeting").rect;
    let middle = greeting[1] + greeting[3] / 2.0;
    assert!(
        middle > COMPACT.1 * 0.3 && middle < COMPACT.1 * 0.6,
        "the greeting sits in the middle of the page: {greeting:?}"
    );
    assert!(!has(&rt, "recents-heading") && !has(&rt, "needs-you"));
}

#[test]
fn the_composer_stays_and_says_why_when_chat_is_not_offered_or_no_agent_is_listed() {
    let (mut state, _) = signed_in(COMPACT);
    state.admitted.chat = false;
    let rt = run(state, COMPACT, false);
    let field = find(&rt, "composer");
    assert!(!field.focusable, "nothing is typed");
    assert!(
        field
            .label
            .unwrap_or_default()
            .contains("Chat is not offered on this instance."),
        "the reason is the field's"
    );
    assert!(!find(&rt, "send").focusable, "nothing is sent");

    let (state, _) = signed_in(COMPACT);
    let mut rt = run(state, COMPACT, false);
    let label = find(&rt, "composer").label.unwrap_or_default();
    assert!(
        label.contains("No agent is available to talk to yet."),
        "{label}"
    );
    rt.update(|s, _| with_agents(s, &["builder"]));
    rt.frame(1.0 / 60.0);
    assert!(
        find(&rt, "composer").focusable,
        "the composer opens once the directory lists an agent"
    );
}

#[test]
fn the_first_send_pushes_the_conversation_over_home_and_back_returns() {
    let (mut state, _) = signed_in(COMPACT);
    with_agents(&mut state, &["builder"]);
    state.conversation.draft = TextEdit::new("Fix the build");
    let mut rt = run(state, COMPACT, false);
    tap(&mut rt, "send");
    settle(&mut rt);
    assert_eq!(rt.state.routes.root(), &Screen::Home);
    assert_eq!(rt.state.routes.top(), &Screen::Chat);
    let open = rt.state.conversation.open.as_ref();
    assert_eq!(
        open.map(|open| open.agent.as_str()),
        Some("builder"),
        "the conversation is open at once"
    );
    assert!(has(&rt, BACK_KEY) && !has(&rt, TOGGLE_KEY));
    assert!(
        has(&rt, "session:header:new"),
        "the title lands from the composer's agent"
    );
    tap(&mut rt, BACK_KEY);
    settle(&mut rt);
    assert_eq!(rt.state.routes.top(), &Screen::Home);
    assert!(has(&rt, TOGGLE_KEY));
}

#[test]
fn a_recent_row_opens_its_conversation_over_home() {
    let mut rt = run(scenes::home(), COMPACT, false);
    let row = format!("recent-{}", context(3));
    assert!(
        has(&rt, &format!("session:row:{}", context(3))),
        "the row's title is the flight's source"
    );
    tap(&mut rt, &row);
    settle(&mut rt);
    assert_eq!(rt.state.routes.root(), &Screen::Home);
    assert_eq!(rt.state.routes.top(), &Screen::Chat);
    assert!(rt.state.sent.contains(&Intent::OpenChat(context(3))));
    assert!(rt.state.conversation.is_open(&row_of(3)));
    assert!(has(&rt, &format!("session:header:{}", context(3))));
    assert!(
        !has(&rt, &format!("session:row:{}", context(3))),
        "under the conversation the row is no second source"
    );
}

#[test]
fn a_recent_run_opens_over_the_runs_list() {
    let mut rt = run(scenes::home(), COMPACT, false);
    tap(&mut rt, &format!("recent-{}", context(1)));
    settle(&mut rt);
    assert_eq!(rt.state.routes.root(), &Screen::Runs);
    assert_eq!(rt.state.routes.top(), &Screen::Run(context(1)));
}

#[test]
fn a_form_opened_before_the_agents_arrive_takes_the_first_when_they_do() {
    let (mut state, _) = signed_in(COMPACT);
    state.routes.reset(Screen::Runs);
    state.open_start();
    assert_eq!(state.start_draft.agent, None);
    assert!(
        state.outbox.contains(&Intent::Refresh(Screen::StartRun)),
        "the form asks for the directory again"
    );
    with_agents(&mut state, &["builder", "writer"]);
    assert_eq!(state.start_draft.agent.as_deref(), Some("builder"));
    assert_eq!(state.conversation.agents.len(), 2);
}

#[test]
fn the_launch_page_is_the_canvas_with_the_mark_and_nothing_to_press() {
    let rt = run(scenes::launch(), COMPACT, true);
    assert!(has(&rt, "mark:launch:brand"));
    assert!(!has(&rt, "address") && !has(&rt, "signin-heading"));
    assert!(
        rt.elements().iter().all(|e| !e.focusable),
        "nothing on the launch page takes a press"
    );
    let rt = run(scenes::home_empty(), COMPACT, true);
    assert!(
        has(&rt, "mark:home:brand"),
        "home is the flight's other end"
    );
}
