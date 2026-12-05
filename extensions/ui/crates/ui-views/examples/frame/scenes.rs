//! The example's whole state (the frame's, the transcript's and the
//! composer's) and one named starting state per picture: the frame's own
//! states and every transcript and composer state, all inside the frame.

use std::path::PathBuf;

use systemprompt_models::session::MessageErrorKind;
use systemprompt_models::session::run::AttachmentInput;
use systemprompt_models::session::time::Ago;
use systemprompt_screens::governance::{SyncFailure, SyncLine};
use systemprompt_ui_screens::session_header::HeaderState;
use systemprompt_ui_screens::sidebar::EmptyList;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::composer::{ComposerIntent, ComposerState, SendPhase};
use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::transcript::{
    ApprovalDecision, ApprovalOutcome, Load, RowKind, ShapeKind, ShapeRow, TranscriptIntent,
    TranscriptState,
};

use super::fixture;
use super::state::{FrameDemo, LONG, apply};

pub(crate) const MODEL: &str = "claude-sonnet";

pub(crate) struct FrameExample {
    pub(crate) reduced: bool,
    pub(crate) frame: FrameDemo,
    pub(crate) transcript: TranscriptState,
    pub(crate) composer: ComposerState,
}

impl Default for FrameExample {
    fn default() -> Self {
        Self {
            reduced: false,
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

pub(crate) fn frame_apply(s: &mut FrameExample, intent: FrameIntent) {
    apply(&mut s.frame, intent);
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "the views' Dispatch fn pointer hands the intent over by value"
)]
pub(crate) fn t_apply(s: &mut FrameExample, intent: TranscriptIntent) {
    s.transcript.apply(&intent);
}

// Why: a send from the empty session opens the untitled session, which
// carries the composer to the dock.
#[expect(
    clippy::needless_pass_by_value,
    reason = "the views' Dispatch fn pointer hands the intent over by value"
)]
pub(crate) fn c_apply(s: &mut FrameExample, intent: ComposerIntent) {
    if intent == ComposerIntent::Send && s.composer.can_send() {
        if s.frame.selected.is_none() {
            s.frame.select(s.frame.ids.len() - 1);
        }
        s.composer.accepted();
    }
}

fn session(s: &mut FrameExample, transcript: TranscriptState) {
    s.frame.select(0);
    s.transcript = transcript;
}

// Why: this example draws no docks, so a held request shows only its
// waiting line; once settled its call keeps the record.
fn settled(s: &mut FrameExample, outcome: ApprovalOutcome) {
    session(s, fixture::settled(outcome));
}

// Why: the shape of the ready conversation's last screen, as a host would
// have saved it, so loading draws what will arrive.
fn shaped() -> TranscriptState {
    let shape = [
        (ShapeKind::Other, 37.0),
        (ShapeKind::User, 96.0),
        (ShapeKind::Reply, 100.0),
    ]
    .map(|(kind, height)| ShapeRow { kind, height })
    .to_vec();
    TranscriptState {
        shape,
        ..TranscriptState::default()
    }
}

fn offline() -> TranscriptState {
    let mut state = fixture::ready();
    state.load = Load::Offline;
    state
}

const fn sync_failed(kind: SyncFailure, ago: Ago) -> SyncLine {
    SyncLine::Failed { kind, ago }
}

type Scene = (&'static str, fn(&mut FrameExample));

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
        s.frame.empty = Some(EmptyList::Loading);
    }),
    ("no-sessions", |s| {
        s.frame.empty = Some(EmptyList::NoSessions);
    }),
    ("no-matches", |s| s.frame.empty = Some(EmptyList::NoMatches)),
    ("collapsed", |s| {
        s.frame.open = false;
        s.frame.select(0);
    }),
    ("sync-failed", |s| {
        s.frame.sync = sync_failed(SyncFailure::Unreachable, Ago::Minutes(2));
    }),
    ("empty-project", |s| {
        s.frame.project = None;
        s.frame.empty = Some(EmptyList::NoSessions);
    }),
    ("long-names", |s| {
        s.frame.titles[0] = Some(LONG.to_owned());
        if let Some(project) = s.frame.project.as_mut() {
            "a-project-with-a-very-long-name-indeed".clone_into(&mut project.name);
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
    ("compact", |s| {
        s.frame.compact = true;
        s.frame.sync = sync_failed(SyncFailure::Refused, Ago::JustNow);
    }),
    ("ready", |s| session(s, fixture::ready())),
    ("loading", |s| session(s, TranscriptState::default())),
    ("loading-shaped", |s| session(s, shaped())),
    ("streaming", |s| {
        session(s, fixture::streaming().1);
        s.composer.phase = SendPhase::Streaming;
    }),
    ("streaming-large-text", |s| {
        session(s, fixture::streaming().1);
        s.composer.phase = SendPhase::Streaming;
    }),
    ("streaming-reduced-motion", |s| {
        s.reduced = true;
        session(s, fixture::streaming().1);
        s.composer.phase = SendPhase::Streaming;
    }),
    ("long-title", |s| {
        s.frame.titles[0] = Some("Fix the login flow for expired refresh tokens".to_owned());
        session(s, fixture::ready());
    }),
    ("approval", |s| session(s, fixture::approval().1)),
    ("approval-large-text", |s| session(s, fixture::approval().1)),
    ("approval-reduced-motion", |s| {
        s.reduced = true;
        session(s, fixture::approval().1);
    }),
    ("approval-decided", |s| {
        settled(s, ApprovalOutcome::Decided(ApprovalDecision::Allowed));
    }),
    ("approval-elsewhere", |s| {
        settled(
            s,
            ApprovalOutcome::DecidedElsewhere {
                decision: ApprovalDecision::Denied,
                by: Some("Sam".to_owned()),
            },
        );
    }),
    ("approval-timed-out", |s| {
        settled(s, ApprovalOutcome::TimedOut);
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
        s.frame.sync = sync_failed(SyncFailure::Unreachable, Ago::Minutes(12));
        session(s, offline());
    }),
    ("tool-open", |s| {
        let mut state = fixture::ready();
        let keys = state
            .rows
            .rows
            .iter()
            .filter(|r| matches!(r.kind, RowKind::Tool(_)))
            .map(|r| r.key.clone())
            .skip(1);
        state.expanded.extend(keys);
        session(s, state);
    }),
    ("new-below", |s| {
        let mut state = fixture::streaming().1;
        state.following = false;
        state.unseen = 3;
        session(s, state);
        s.composer.phase = SendPhase::Streaming;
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
