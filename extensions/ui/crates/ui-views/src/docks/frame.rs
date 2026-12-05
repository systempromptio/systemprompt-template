//! The glue between a held request and the kit's dock frame: what each kind
//! of request gives the frame (its title, its body, its actions and the
//! keys that answer it), and the one way a frame action carries an intent.

use systemprompt_ui_components::dock_frame::{FrameAction, FrameActionKind, KeyHint};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::El;

use systemprompt_ui_components::locale::Locale;

use super::request_notice::NoticeKind;
use super::{
    DockHost, DockIntent, DockRequest, DockState, approval, artifact_action, notice, question,
    review,
};

// Why: what a held request puts in the frame; `busy` marks an answer in
// flight.
pub(super) struct Held {
    pub locale: Locale,
    pub title: String,
    pub lead: Option<String>,
    pub body: Vec<El>,
    pub actions: Vec<FrameAction>,
    pub hints: Vec<KeyHint>,
    pub busy: bool,
    // Why: a stage whose body is a field the person types in is drawn whole,
    // never inside the capped scroll where the field can sit out of view.
    pub uncapped: bool,
}

impl Held {
    pub(super) fn new(locale: Locale, title: impl Into<String>) -> Self {
        Self {
            locale,
            title: title.into(),
            lead: None,
            body: Vec::new(),
            actions: Vec::new(),
            hints: Vec::new(),
            busy: false,
            uncapped: false,
        }
    }
}

// Why: every press in the frame hands the host one intent; nothing in a
// frame talks to the session.
pub(super) fn act<S: 'static>(
    key: impl Into<String>,
    label: &str,
    kind: FrameActionKind,
    host: DockHost<S>,
    intent: DockIntent,
) -> FrameAction {
    let send = host.send;
    FrameAction::new(key, label)
        .kind(kind)
        .on_press(move |s: &mut S| send(s, intent.clone()))
}

pub(super) fn hint(keys: &'static str, does: &str) -> KeyHint {
    KeyHint {
        keys,
        does: does.to_owned(),
    }
}

// Why: an approval or a question shown while the connection is out stays
// answerable; the answer waits for the connection, and says so.
pub(super) fn offline(state: &DockState) -> bool {
    state.notice(NoticeKind::Offline).is_some()
}

pub(super) fn held<S: 'static>(
    t: &Tokens,
    state: &DockState,
    head: &DockRequest,
    size: SizeClass,
    host: DockHost<S>,
) -> Held {
    let l = state.locale;
    match head {
        DockRequest::Approval(a) => approval::held((t, l), a, offline(state), size, host),
        DockRequest::Question(q) => question::held((t, l), q, offline(state), size, host),
        DockRequest::Review(r) => review::held((t, l), r, size, host),
        DockRequest::Notice(n) => notice::held((t, l), n, size, host),
        DockRequest::ArtifactAction(a) => artifact_action::held((t, l), a, size, host),
    }
}
