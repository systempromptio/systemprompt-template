//! The live window as `main` draws it, in the tour's runtime: the view the
//! installed app runs, over the live state, held to the native bar's tree
//! rules that until now only the fixture hosts met (NF-39). Two of these
//! name open rows of the register and stay red until the row is fixed: the
//! bar the host hands the system (NF-23) and the sidebar's foot (NF-27).

use systemprompt_engine::run::{EngineEvent, RunStatus};
use systemprompt_engine::store::{
    AssistantMessage, Change, IdClock, MessageId, Part, PartBody, UserMessage,
};
use systemprompt_ui_tour::cell::BRAND_SCHEME;
use systemprompt_ui_tour::{Capture, Script, native};

use super::super::effect::Listed;
use super::super::prefs::FIRST_SIZE;
use super::super::{Event, LiveApp, view};
use super::sessions::row;
use super::{session, signed_in};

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
    let reply = AssistantMessage::new(&clock, session(3), user.id.clone(), "build", "claude-sonnet");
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
fn the_live_home_page_keeps_the_native_rules() {
    let got = held("home", &HOME);
    for part in ["titlebar", "sidebar", "composer"] {
        assert!(within(&got, part) > 0, "the live window draws no {part}");
    }
}

#[test]
fn the_live_window_mid_reply_keeps_the_native_rules() {
    let got = held("mid-reply", &REPLYING);
    for part in ["titlebar", "sidebar", "session-header", "transcript", "composer"] {
        assert!(within(&got, part) > 0, "the live window draws no {part}");
    }
}

// Why: NF-27. A foot that is a lone dot names no account and no instance;
// words are drawn there once the foot takes them.
#[test]
fn the_sidebar_foot_says_whose_window_this_is() {
    let got = HOME.capture(BRAND_SCHEME[0]);
    let words = got
        .geometry
        .iter()
        .filter(|g| g.chain.iter().any(|k| k == "sidebar-foot"))
        .filter(|g| g.visible[2] > 0.0 && g.visible[3] > 0.0 && g.text_size.is_some())
        .count();
    assert!(words > 0, "NF-27: the sidebar's foot draws no words, only its sync dot");
}

// Why: NF-23. Until the host hands the system the height of the view's own
// bar, Windows draws its caption over it and the window has two header rows.
#[test]
fn the_host_draws_one_header_row() {
    let theme = systemprompt_ui_views::components::theme::current();
    assert!(
        view::title_bar(theme).is_some(),
        "NF-23: the host passes no title bar, so the system caption stays above the app's own"
    );
}
