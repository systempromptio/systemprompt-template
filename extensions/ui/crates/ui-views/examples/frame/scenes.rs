//! The example's whole state (the frame's, the transcript's and the
//! composer's) and one named starting state per picture: the frame's own
//! states and every transcript and composer state, all inside the frame.

use std::path::PathBuf;

use systemprompt_device::view::SyncErrorKind;
use systemprompt_engine::run::AttachmentInput;
use systemprompt_engine::store::MessageErrorKind;
use systemprompt_harness::client::screen::governance::{Ago, SyncLine};
use systemprompt_harness::client::screen::session_header::HeaderState;
use systemprompt_harness::client::screen::sidebar::EmptyList;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::composer::{ComposerIntent, ComposerState, SendPhase};
use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::transcript::{Load, RowKind, TranscriptIntent, TranscriptState};

use super::fixture;
use super::state::{FrameDemo, LONG, apply};

pub(crate) const MODEL: &str = "claude-sonnet";

pub(crate) struct Demo {
    pub(crate) frame: FrameDemo,
    pub(crate) transcript: TranscriptState,
    pub(crate) composer: ComposerState,
}

impl Default for Demo {
    fn default() -> Self {
        Self {
            frame: FrameDemo::default(),
            transcript: fixture::ready(),
            composer: ComposerState {
                model: Some(MODEL.to_owned()),
                tokens: Some(24_630),
                ..ComposerState::default()
            },
        }
    }
}

pub(crate) fn frame_apply(s: &mut Demo, intent: FrameIntent) {
    apply(&mut s.frame, intent);
}

pub(crate) fn t_apply(s: &mut Demo, intent: TranscriptIntent) {
    s.transcript.apply(&intent);
}

// Why: a send from the empty session opens the untitled session, which
// carries the composer to the dock.
pub(crate) fn c_apply(s: &mut Demo, intent: ComposerIntent) {
    if intent == ComposerIntent::Send && s.composer.can_send() {
        if s.frame.selected.is_none() {
            s.frame.select(s.frame.ids.len() - 1);
        }
        s.composer.accepted();
    }
}

fn session(s: &mut Demo, transcript: TranscriptState) {
    s.frame.select(0);
    s.transcript = transcript;
}

fn sync_failed(kind: SyncErrorKind, ago: Ago) -> SyncLine {
    SyncLine::Failed { kind, ago }
}

type Scene = (&'static str, fn(&mut Demo));

pub(crate) const SCENES: &[Scene] = &[
    ("empty", |_| {}),
    ("selected", |s| s.frame.select(1)),
    ("header-loading", |s| {
        s.frame.select(0);
        s.frame.header = Some(HeaderState::Loading);
    }),
    ("header-missing", |s| {
        s.frame.select(0);
        s.frame.header = Some(HeaderState::Missing);
    }),
    ("sessions-loading", |s| {
        s.frame.empty = Some(EmptyList::Loading)
    }),
    ("no-sessions", |s| {
        s.frame.empty = Some(EmptyList::NoSessions)
    }),
    ("no-matches", |s| s.frame.empty = Some(EmptyList::NoMatches)),
    ("collapsed", |s| {
        s.frame.open = false;
        s.frame.select(0);
    }),
    ("sync-failed", |s| {
        s.frame.sync = sync_failed(SyncErrorKind::Unreachable, Ago::Minutes(2));
    }),
    ("empty-project", |s| {
        s.frame.project = None;
        s.frame.empty = Some(EmptyList::NoSessions);
    }),
    ("long-names", |s| {
        s.frame.titles[0] = Some(LONG.to_owned());
        if let Some(project) = s.frame.project.as_mut() {
            project.name = "a-project-with-a-very-long-name-indeed".to_owned();
            project.directory = PathBuf::from(format!(
                "/home/someone/{}/enterprise-demo",
                "nested/".repeat(12)
            ));
        }
        s.frame.select(0);
    }),
    ("drawer-open", |s| {
        s.frame.open = true;
        s.frame.drawer.open();
    }),
    ("inspector-open", |s| {
        s.frame.inspector_drawer.open();
        s.frame.select(1);
        s.frame.inspector = true;
        s.frame.open = true;
    }),
    ("compact", |s| {
        s.frame.compact = true;
        s.frame.sync = sync_failed(SyncErrorKind::Refused, Ago::JustNow);
    }),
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
        session(s, fixture::failed_reply(MessageErrorKind::Api));
    }),
    ("failed", |s| {
        let failed = TranscriptState {
            load: Load::Failed {
                cause: "The instance did not answer".to_owned(),
            },
            ..TranscriptState::default()
        };
        session(s, failed);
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
            .filter(|r| matches!(r.kind, RowKind::Tool(_)))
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
];
