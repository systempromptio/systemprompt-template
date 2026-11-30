//! The transcript and composer in each of their states, inside the real
//! frame, for headless pictures:
//!   cargo run -p systemprompt-ui-views --example conversation -- [--brand
//! graphite]       --scene <state> --theme light|dark --snap <png> [--size WxH]
//! The size class follows the width `--size` gives. Every other flag goes to
//! Rune's tooling parser, as the desktop host does.

#[path = "../../tests/conv/fixture.rs"]
#[allow(
    dead_code,
    reason = "the fixture is shared with the tests, which use the rest"
)]
mod fixture;
#[path = "../frame/state.rs"]
#[allow(
    dead_code,
    reason = "the frame example's state, of which this one uses part"
)]
mod frame_state;

use std::path::PathBuf;

use frame_state::{CLASS, WIDTH};
use systemprompt_engine::run::AttachmentInput;
use systemprompt_engine::store::MessageErrorKind;
use systemprompt_harness::client::screen::frame::{FrameModel, MainArea, TitleBarModel};
use systemprompt_harness::client::screen::governance::InstanceName;
use systemprompt_harness::client::screen::session_header::HeaderState;
use systemprompt_ui_views::components::theme::rune::{App, AppSpec, Cx, El, TextEdit};
use systemprompt_ui_views::components::theme::{Embedded, UiTheme, current, install};
use systemprompt_ui_views::composer::{
    ComposerHost, ComposerIntent, ComposerState, Insets, Placement, SendPhase, composer,
    empty_session,
};
use systemprompt_ui_views::frame::{
    FrameEvents, FrameIntent, FrameParts, SidebarParts, SizeClass, TitleBarStatus, frame,
    session_header, sidebar, titlebar,
};
use systemprompt_ui_views::transcript::{
    Load, TranscriptHost, TranscriptIntent, TranscriptState, transcript,
};

const TITLE: &str = "Conversation views";
const SIZE: (f32, f32) = (1280.0, 800.0);

#[derive(Default)]
struct ConversationDemo {
    frame: frame_state::FrameDemo,
    transcript: TranscriptState,
    composer: ComposerState,
    empty: bool,
}

fn frame_apply(s: &mut ConversationDemo, intent: FrameIntent) {
    frame_state::apply(&mut s.frame, intent);
}

fn t_apply(s: &mut ConversationDemo, intent: TranscriptIntent) {
    s.transcript.apply(&intent);
}

fn c_apply(s: &mut ConversationDemo, intent: ComposerIntent) {
    if intent == ComposerIntent::Send && s.composer.can_send() {
        s.empty = false;
        s.composer.accepted();
    }
}

const T_HOST: TranscriptHost<ConversationDemo> = TranscriptHost {
    read: |s| &s.transcript,
    write: |s| &mut s.transcript,
    send: t_apply,
};

const C_HOST: ComposerHost<ConversationDemo> = ComposerHost {
    state: |s| &mut s.composer,
    send: c_apply,
};

fn view(state: &ConversationDemo, cx: &mut Cx<ConversationDemo>) -> El {
    let t = current().tokens(cx.system_dark());
    let size = CLASS.get().copied().unwrap_or_default();
    let f = &state.frame;
    let open = if size.is_compact() {
        f.drawer.is_open()
    } else {
        f.open
    };
    let instance = InstanceName::Label("Production".to_owned());
    let status = TitleBarStatus {
        instance: Some(&instance),
        sync: f.sync,
        window_controls: cx.titlebar_inset(),
        inspector: None,
    };
    let bar = TitleBarModel {
        sidebar_open: open,
        project: f.project.clone(),
        projects: 2,
        signed_in: true,
    };
    let side = SidebarParts {
        destinations: &[],
        search: None,
        filter: None,
        status,
        signed_in: true,
        open,
    };
    let model = FrameModel::<()> {
        gated: false,
        sidebar_open: open,
        main: if state.empty {
            MainArea::Home
        } else {
            MainArea::Session(f.ids[0].clone())
        },
    };
    let safe = cx.safe_area();
    let insets = Insets {
        keyboard: cx.keyboard_inset(),
        safe_bottom: safe[2],
    };
    let main = if state.empty {
        let centred = composer(t, &state.composer, C_HOST, size, Placement::Centred);
        let ideas = [
            "Review the open pull request".to_owned(),
            "Explain this project".to_owned(),
            "Fix the failing test".to_owned(),
        ];
        empty_session(t, &ideas, centred, size, c_apply)
    } else {
        transcript(t, &state.transcript, T_HOST, size)
    };
    let mut parts = FrameParts::new(
        titlebar(t, &bar, &status, size, frame_apply),
        sidebar(t, &f.sidebar(), side, size, frame_apply),
        main,
    );
    if !state.empty {
        parts.header = Some(session_header(
            t,
            f.header.as_ref().unwrap_or(&HeaderState::Loading),
            &f.ids[0],
            size,
            frame_apply,
        ));
        parts.composer = Some(composer(
            t,
            &state.composer,
            C_HOST,
            size,
            Placement::Docked(insets),
        ));
    }
    parts.drawer = f.drawer;
    parts.inspector_drawer = f.inspector_drawer;
    parts.reduced_motion = cx.is_reduced_motion();
    parts.safe_area = safe;
    parts.width = WIDTH.get().copied().unwrap_or(SIZE.0);
    let events = FrameEvents {
        send: frame_apply,
        drawer: |s: &mut ConversationDemo| &mut s.frame.drawer,
        inspector: |s: &mut ConversationDemo| &mut s.frame.inspector_drawer,
    };
    frame(t, &model, size, parts, events)
}

fn session(s: &mut ConversationDemo, transcript: TranscriptState) {
    s.frame.select(0);
    s.composer.model = Some("claude-sonnet".to_owned());
    s.transcript = transcript;
}

type Scene = (&'static str, fn(&mut ConversationDemo));

const SCENES: &[Scene] = &[
    ("ready", |s| session(s, fixture::ready())),
    ("loading", |s| session(s, TranscriptState::default())),
    ("streaming", |s| {
        session(s, fixture::streaming().1);
        s.composer.phase = SendPhase::Streaming;
    }),
    ("approval", |s| session(s, fixture::approval().1)),
    ("approval-refused", |s| {
        let mut state = fixture::approval().1;
        let call = state.approvals[0].call.clone();
        state.refuse(&call, "The instance could not record the answer");
        session(s, state);
    }),
    ("policy", |s| session(s, fixture::policy())),
    ("error", |s| {
        session(s, fixture::failed_reply(MessageErrorKind::Api))
    }),
    ("failed", |s| {
        session(
            s,
            TranscriptState {
                load: Load::Failed {
                    cause: "The instance did not answer".to_owned(),
                },
                ..TranscriptState::default()
            },
        );
    }),
    ("offline", |s| {
        let mut state = fixture::ready();
        state.load = Load::Offline;
        session(s, state);
    }),
    ("tool-open", |s| {
        let mut state = fixture::ready();
        let keys: Vec<String> = state
            .rows
            .rows
            .iter()
            .filter(|r| matches!(r.kind, systemprompt_ui_views::transcript::RowKind::Tool(_)))
            .map(|r| r.key.clone())
            .collect();
        state.expanded.extend(keys.into_iter().skip(1));
        session(s, state);
    }),
    ("new-below", |s| {
        let mut state = fixture::streaming().1;
        state.following = false;
        state.unseen = 3;
        session(s, state);
    }),
    ("composer-attachments", |s| {
        session(s, fixture::ready());
        s.composer.draft = TextEdit::new("Review these two files for the token change.");
        s.composer.attachments = vec![
            AttachmentInput::Path(PathBuf::from("src/auth/login.rs")),
            AttachmentInput::Path(PathBuf::from("tests/login.rs")),
        ];
    }),
    ("send-failed", |s| {
        session(s, fixture::ready());
        s.composer.draft = TextEdit::new("Add a test for an expired token.");
        s.composer.failed("The instance did not answer");
    }),
    ("empty", |s| {
        s.empty = true;
        s.composer.model = Some("claude-sonnet".to_owned());
    }),
];

fn main() {
    let mut brand = Embedded::Systemprompt;
    let mut rest = Vec::new();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--size" {
            let size = args.next().unwrap_or_default();
            if let Some(width) = size.split('x').next().and_then(|w| w.parse::<f32>().ok()) {
                CLASS.get_or_init(|| SizeClass::from_width(width));
                WIDTH.get_or_init(|| width);
            }
            rest.push(arg);
            rest.push(size);
        } else if arg == "--brand" {
            brand = args
                .next()
                .and_then(|id| Embedded::from_id(&id))
                .unwrap_or(brand);
        } else {
            rest.push(arg);
        }
    }
    let theme = UiTheme::embedded(brand);
    install(theme);
    App::new(AppSpec::<ConversationDemo> {
        scenes: SCENES,
        fonts: theme.fonts(),
        families: theme.families(),
        ..AppSpec::new(TITLE, SIZE, ConversationDemo::default, view)
    })
    .args(rest)
    .run();
}
