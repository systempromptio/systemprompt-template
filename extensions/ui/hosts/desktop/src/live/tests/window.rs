//! The live window as `main` draws it, in the tour's runtime: the view the
//! installed app runs, over the live state, held to the native bar's tree
//! rules (NF-39): the sidebar beside a new session, a session mid-reply and
//! Home, which carries the destinations and the account's words (NF-27),
//! the working pane beside the conversation, and the one bar the host hands
//! the system (NF-23).

use systemprompt_engine::run::{EngineEvent, RunStatus};
use systemprompt_engine::store::{Change, IdClock, MessageId};
use systemprompt_models::session::{AssistantMessage, Part, PartBody, UserMessage};
use systemprompt_ui_tour::cell::BRAND_SCHEME;
use systemprompt_ui_tour::{Capture, Script, native};

use super::super::destinations::notifications;
use super::super::effect::Listed;
use super::super::prefs::FIRST_SIZE;
use super::super::settings::SETTINGS_ID;
use super::super::{Event, LiveApp, intents, view};
use super::sessions::row;
use super::{session, signed_in};
use systemprompt_ui_views::settings::SETTINGS_KEY;

fn home() -> LiveApp {
    let mut app = signed_in();
    app.on(Event::Sessions(Ok(Listed {
        roots: vec![row(1, 10), row(2, 20)],
        children: Vec::new(),
    })));
    app.take_effects();
    app
}

// Why: a session mid-reply, the state the owner judged: a prompt, the
// start of its answer, and the run still going.
fn replying() -> LiveApp {
    let mut app = home();
    app.on(Event::Started(Ok(row(3, 30))));
    let clock = IdClock::new();
    let user = UserMessage::new(&clock, session(3), "build", "claude-sonnet");
    let reply = AssistantMessage::new(
        &clock,
        session(3),
        user.id.clone(),
        "build",
        "claude-sonnet",
    );
    let part = |message: &MessageId, text: &str| {
        let body = PartBody::Text {
            text: text.to_owned(),
            synthetic: false,
        };
        Change::PartUpdated(Part::new(&clock, session(3), message.clone(), body))
    };
    let asked = part(&user.id, "Explain this project");
    let answered = part(&reply.id, "This project is");
    app.on(Event::Changes(vec![
        Change::MessageUpdated(user.into()),
        asked,
        Change::MessageUpdated(reply.into()),
        answered,
    ]));
    app.on(Event::Engine(vec![EngineEvent::Status {
        session: session(3),
        status: RunStatus::Busy,
    }]));
    app.take_effects();
    app
}

fn inbox_admitted() -> LiveApp {
    let mut app = home();
    app.on(Event::Enabled(Some(vec![notifications::ID.to_owned()])));
    app.take_effects();
    app
}

// Why: the instance refuses the inbox, which the sidebar lists disabled.
fn inbox_refused() -> LiveApp {
    let mut app = home();
    app.on(Event::Enabled(Some(vec!["governance".to_owned()])));
    app.take_effects();
    app
}

// Why: the inbox opened in the working pane beside a session mid-reply.
fn inbox_beside() -> LiveApp {
    let mut app = replying();
    app.on(Event::Enabled(Some(vec![notifications::ID.to_owned()])));
    intents::frame(
        &mut app,
        systemprompt_ui_views::frame::FrameIntent::OpenDestination(notifications::ID.to_owned()),
    );
    super::super::work::show_section(
        &mut app,
        systemprompt_ui_views::frame::work::DestinationView::Inbox,
        systemprompt_ui_views::frame::work::SectionMode::Chat,
    );
    app.take_effects();
    app
}

const INBOX_ADMITTED: Script<LiveApp> = Script {
    seed: inbox_admitted,
    view: view::view,
    regular: FIRST_SIZE,
    steps: &[],
};

const INBOX_REFUSED: Script<LiveApp> = Script {
    seed: inbox_refused,
    view: view::view,
    regular: FIRST_SIZE,
    steps: &[],
};

const INBOX_BESIDE: Script<LiveApp> = Script {
    seed: inbox_beside,
    view: view::view,
    regular: FIRST_SIZE,
    steps: &[],
};

fn home_page() -> LiveApp {
    let mut app = home();
    intents::frame(
        &mut app,
        systemprompt_ui_views::frame::FrameIntent::OpenHome,
    );
    app
}

fn settings_page() -> LiveApp {
    let mut app = home();
    intents::frame(
        &mut app,
        systemprompt_ui_views::frame::FrameIntent::OpenDestination(SETTINGS_ID.to_owned()),
    );
    app
}

const SETTINGS_PAGE: Script<LiveApp> = Script {
    seed: settings_page,
    view: view::view,
    regular: FIRST_SIZE,
    steps: &[],
};

const HOME_PAGE: Script<LiveApp> = Script {
    seed: home_page,
    view: view::view,
    regular: FIRST_SIZE,
    steps: &[],
};

const HOME: Script<LiveApp> = Script {
    seed: home,
    view: view::view,
    regular: FIRST_SIZE,
    steps: &[],
};

const REPLYING: Script<LiveApp> = Script {
    seed: replying,
    view: view::view,
    regular: FIRST_SIZE,
    steps: &[],
};

fn held(name: &str, script: &Script<LiveApp>) -> Capture {
    let got = script.capture(BRAND_SCHEME[0]);
    if let Err(broken) = native::check(&got) {
        panic!("the live window, {name}: {broken}");
    }
    got
}

fn within(got: &Capture, part: &str) -> usize {
    got.geometry
        .iter()
        .filter(|g| g.chain.iter().any(|k| k == part))
        .count()
}

#[test]
fn a_new_session_beside_the_sidebar_keeps_the_native_rules() {
    let got = held("new session", &HOME);
    for part in [
        "titlebar",
        "sidebar",
        "home",
        "new-session",
        "column-chat",
        "composer",
    ] {
        assert!(within(&got, part) > 0, "the live window draws no {part}");
    }
    assert_eq!(within(&got, "work-pane"), 0, "a closed pane draws nothing");
}

#[test]
fn the_live_window_mid_reply_keeps_the_native_rules() {
    let got = held("mid-reply", &REPLYING);
    let open = format!("open-{}", session(3).as_str());
    for part in [
        "titlebar",
        open.as_str(),
        "session-header",
        "transcript",
        "composer",
    ] {
        assert!(within(&got, part) > 0, "the live window draws no {part}");
    }
}

#[test]
fn the_home_page_keeps_the_native_rules_and_lists_the_sessions() {
    let got = held("home page", &HOME_PAGE);
    for part in [
        "home-page",
        "search-field",
        "home-sessions",
        "destination-settings",
    ] {
        assert!(within(&got, part) > 0, "the home page draws no {part}");
    }
    assert!(within(&got, &format!("session-{}", session(1).as_str())) > 0);
}

// Why: NF-27. Home says whose window this is: the account row draws the
// instance's name in words, not only an icon.
#[test]
fn the_home_page_says_whose_window_this_is() {
    let got = HOME_PAGE.capture(BRAND_SCHEME[0]);
    let words = got
        .geometry
        .iter()
        .filter(|g| g.chain.iter().any(|k| k == "account"))
        .filter(|g| g.visible[2] > 0.0 && g.visible[3] > 0.0 && g.text_size.is_some())
        .count();
    assert!(
        words > 0,
        "NF-27: Home's account row draws no words, only an icon"
    );
}

// Why: NF-23. Until the host hands the system the height of the view's own
// bar, Windows draws its caption over it and the window has two header rows.
// The one header row spans the window (N5, F-D30): neither the sidebar nor
// the working pane lays a banner, a brand row or a bar of its own.
#[test]
fn the_host_draws_one_header_row() {
    let theme = systemprompt_ui_views::components::theme::current();
    assert!(
        view::title_bar(theme).is_some(),
        "NF-23: the host passes no title bar, so the system caption stays above the app's own"
    );
    let got = INBOX_BESIDE.capture(BRAND_SCHEME[0]);
    let nodes = systemprompt_ui_tour::tree::keyed(&got.tree);
    let banners = nodes
        .iter()
        .filter(|k| k.node.get("role").and_then(|r| r.as_str()) == Some("banner"))
        .count();
    assert_eq!(banners, 1, "the window lays {banners} banners");
    for column in ["column-sidebar", "column-pane"] {
        let inside: Vec<_> = nodes
            .iter()
            .filter(|k| k.chain.iter().rev().skip(1).any(|c| *c == column))
            .collect();
        assert!(!inside.is_empty(), "the live window draws no {column}");
        for k in inside {
            let role = k.node.get("role").and_then(|r| r.as_str());
            assert_ne!(
                role,
                Some("banner"),
                "{column} lays a banner: {:?}",
                k.chain
            );
            let last = k.chain.last().copied().unwrap_or_default();
            assert!(
                !["work-bar", "sidebar-top", "titlebar"].contains(&last),
                "{column} draws a header row of its own: {last}"
            );
        }
    }
}

// Why: NF-27. Settings is a page in the window, held to the same rules,
// with its sections and Sign out on the account section.
#[test]
fn the_settings_page_keeps_the_native_rules() {
    let got = held("settings", &SETTINGS_PAGE);
    for part in [SETTINGS_KEY, "settings-section", "account", "sign-out"] {
        assert!(within(&got, part) > 0, "the settings page draws no {part}");
    }
}

// Why: NF-27 and N11. The sidebar's foot lists the inbox while the
// instance admits notifications, and lists it disabled, rather than hiding
// it, when the instance refuses it.
#[test]
fn the_sidebar_lists_the_inbox_admitted_or_refused() {
    let row = format!("destination-{}", notifications::ID);
    let got = INBOX_ADMITTED.capture(BRAND_SCHEME[0]);
    assert!(within(&got, &row) > 0, "the sidebar draws no inbox");
    let refused = INBOX_REFUSED.capture(BRAND_SCHEME[0]);
    assert!(
        within(&refused, &row) > 0,
        "the sidebar hides the refused inbox"
    );
}

// Why: F-D30. A destination opens in the working pane; the conversation
// stays in the centre column, and the header row's trail zone carries the
// pane's layer with the destination's tab selected.
#[test]
fn a_destination_opens_in_the_pane_beside_the_conversation() {
    let got = held("inbox beside a session", &INBOX_BESIDE);
    for part in [
        "column-chat",
        "transcript",
        "column-pane",
        "work-pane",
        "work-body",
    ] {
        assert!(within(&got, part) > 0, "the live window draws no {part}");
    }
    let tab = format!("layer-pane.{}", notifications::ID);
    let nodes = systemprompt_ui_tour::tree::keyed(&got.tree);
    let drawn = nodes
        .iter()
        .find(|k| k.chain.last().copied() == Some(tab.as_str()))
        .unwrap_or_else(|| panic!("the header draws no {tab}"));
    assert!(
        drawn.chain.contains(&"bar-trail"),
        "{tab} is not in the trail zone: {:?}",
        drawn.chain
    );
    let checked = drawn
        .node
        .get("states")
        .and_then(|s| s.as_array())
        .is_some_and(|s| s.iter().any(|v| v.as_str() == Some("checked")));
    assert!(checked, "the inbox's tab is not selected in the header");
}
