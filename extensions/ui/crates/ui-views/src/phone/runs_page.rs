//! The Runs destination drawn: the start sheet; a run's events on the
//! shared transcript with, docked under it, a line for the approvals it
//! waits on, its outputs, the cancel confirmation and the composer that
//! steers it; the outputs page; and the session header with the run's
//! state and mode.

use systemprompt_mobile::SessionState;
use systemprompt_screens::store::SessionId;
use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::chip::{Chip, ChipTone};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, TextEdit, col, row};
use systemprompt_ui_components::typography;

use super::runs::{RunPage, RunsAsk, outputs_route, page_of};
use super::runs_flow::{ask, on_cancel, on_start};
use super::runs_model::{header as header_state, mode_words, outputs, start, state_words};
use super::transcript_fold::session_id;
use super::{PhoneShell, Route, apply};
use crate::composer::{
    ComposerExtras, ComposerHost, ComposerIntent, ComposerOffers, Placement, composer_with,
};
use crate::frame::{HeaderParts, session_header};
use crate::governance::touch_height;
use crate::runs::{CancelModel, StartFields, cancel_card, start_sheet};
use crate::transcript::{TranscriptHost, TranscriptIntent, transcript};

const OUTPUTS: &str = "Outputs";
const APPROVALS: &str = "Open approvals";

const TRANSCRIPT: TranscriptHost<PhoneShell> = TranscriptHost {
    read: |s| &s.runs.transcript,
    write: |s| &mut s.runs.transcript,
    send: on_transcript,
};

const STEER: ComposerHost<PhoneShell> = ComposerHost {
    state: |s| &mut s.runs.steer,
    send: on_steer,
    offers: ComposerOffers {
        attach: false,
        edit_last: false,
        commands: false,
        mentions: false,
    },
};

fn on_transcript(shell: &mut PhoneShell, intent: TranscriptIntent) {
    match intent {
        TranscriptIntent::ToggleRow(_) | TranscriptIntent::JumpToEnd => {
            shell.runs.transcript.apply(&intent);
        },
        TranscriptIntent::Retry(_) | TranscriptIntent::RetryLoad => {
            if matches!(shell.runs.opening, super::chat::Opening::Failed { .. }) {
                shell.runs.held = None;
            } else {
                ask(shell, RunsAsk::RefreshRun);
            }
        },
        // Why: a run's approvals are answered on the Approvals page its
        // line opens; its transcript holds no cards and nothing earlier.
        TranscriptIntent::Approve(_)
        | TranscriptIntent::Deny(_)
        | TranscriptIntent::DenyWithFeedback(..)
        | TranscriptIntent::AlwaysAllow(_)
        | TranscriptIntent::CancelAlways(_)
        | TranscriptIntent::ApproveAlways(_)
        | TranscriptIntent::LoadEarlier
        | TranscriptIntent::CopyMessage(_)
        | TranscriptIntent::RevertTo(_) => {},
    }
}

fn on_steer(shell: &mut PhoneShell, intent: ComposerIntent) {
    match intent {
        ComposerIntent::Send => {
            let text = shell.runs.steer.draft.text.trim().to_owned();
            if !text.is_empty() {
                shell.runs.steer.draft = Default::default();
                ask(shell, RunsAsk::Steer { text });
            }
        },
        ComposerIntent::Stop => shell.runs.confirming_cancel = true,
        // Why: a run is steered with words only; its agent is set.
        ComposerIntent::EditLast
        | ComposerIntent::Attach
        | ComposerIntent::RemoveAttachment(_)
        | ComposerIntent::PickModel
        | ComposerIntent::UseSuggestion(_)
        | ComposerIntent::Dictate
        | ComposerIntent::Commands
        | ComposerIntent::Mentions
        | ComposerIntent::Command(_)
        | ComposerIntent::Mention(_)
        | ComposerIntent::PasteImage => {},
    }
}

fn prompt(shell: &mut PhoneShell) -> &mut TextEdit {
    &mut shell.runs.start.prompt
}

fn repository(shell: &mut PhoneShell) -> &mut TextEdit {
    &mut shell.runs.start.repository
}

fn git_ref(shell: &mut PhoneShell) -> &mut TextEdit {
    &mut shell.runs.start.git_ref
}

fn refresh_run(shell: &mut PhoneShell) {
    ask(shell, RunsAsk::RefreshRun);
}

pub(super) fn page(t: &'static Tokens, shell: &PhoneShell, route: &Route, size: SizeClass) -> El {
    match page_of(route) {
        Some(RunPage::Run(_)) => transcript(t, &shell.runs.transcript, TRANSCRIPT, size),
        Some(RunPage::Outputs(_)) => crate::runs::outputs(t, &outputs(shell), size, refresh_run),
        Some(RunPage::Start) | None => {
            let draft = &shell.runs.start;
            let fields = StartFields {
                prompt: &draft.prompt,
                repository: &draft.repository,
                git_ref: &draft.git_ref,
                prompt_lens: prompt,
                repository_lens: repository,
                git_ref_lens: git_ref,
                send: on_start,
            };
            start_sheet(t, &start(shell), fields, size)
        },
    }
}

fn link(t: &Tokens, key: &str, words: String, action: &str, to: Route, size: SizeClass) -> El {
    let open = ButtonProps::new(format!("{key}-open"), action.to_owned())
        .kind(ButtonKind::Ghost)
        .size(ButtonSize::Small)
        .view(t, move |shell: &mut PhoneShell| {
            shell.stack.push(to.clone())
        })
        .min_h(touch_height(t, size));
    row()
        .key(key.to_owned())
        .role("group")
        .label(words.clone())
        .w_full()
        .gap(t.layout.space.xs)
        .center_y()
        .child(
            typography::meta(t, size, words)
                .grow(1.0)
                .truncate()
                .a11y_hidden(),
        )
        .child(open)
}

pub(super) fn dock(
    t: &'static Tokens,
    shell: &PhoneShell,
    route: &Route,
    size: SizeClass,
) -> Option<El> {
    let Some(RunPage::Run(context)) = page_of(route) else {
        return None;
    };
    let detail = shell.runs.detail.as_ref();
    let summary = detail.and_then(|d| d.summary.as_ref());
    let mut lines: Vec<El> = Vec::new();
    if let Some(waiting) =
        summary.filter(|s| s.state == SessionState::AwaitingApproval || s.pending_approvals > 0)
    {
        let words = format!(
            "{}: {}",
            state_words(SessionState::AwaitingApproval),
            waiting.pending_approvals.max(1)
        );
        lines.push(link(
            t,
            "run-waiting",
            words,
            APPROVALS,
            Route::root(super::approvals::ID),
            size,
        ));
    }
    let count = detail.map_or(0, |d| d.outputs.len());
    if count > 0 {
        lines.push(link(
            t,
            "run-outputs",
            format!("{OUTPUTS}: {count}"),
            OUTPUTS,
            outputs_route(&context),
            size,
        ));
    }
    if shell.runs.confirming_cancel {
        let model = CancelModel {
            cancelling: detail.is_some_and(|d| d.cancelling),
            fault: detail
                .and_then(|d| d.control_fault.as_ref())
                .map(|f| super::chat::cause(f).to_owned()),
        };
        lines.push(cancel_card(t, &model, size, on_cancel));
    }
    let more = ComposerExtras {
        model_chip: false,
        control_fault: detail
            .filter(|_| !shell.runs.confirming_cancel)
            .and_then(|d| d.control_fault.as_ref())
            .map(|f| super::chat::cause(f).to_owned()),
        ..ComposerExtras::default()
    };
    let steer = composer_with(t, &shell.runs.steer, STEER, size, Placement::Docked, &more);
    Some(
        col()
            .key("run-dock")
            .w_full()
            .gap(t.layout.space.xs)
            .children(lines)
            .child(steer),
    )
}

pub(super) fn header(
    t: &'static Tokens,
    shell: &PhoneShell,
    route: &Route,
    size: SizeClass,
) -> Option<El> {
    let Some(RunPage::Run(context) | RunPage::Outputs(context)) = page_of(route) else {
        return None;
    };
    let session: SessionId = session_id(&context)?;
    let state = header_state(shell);
    let line = session_header(
        t,
        &HeaderParts {
            state: &state,
            session: &session,
        },
        size,
        apply,
    );
    let summary = shell.runs.detail.as_ref().and_then(|d| d.summary.as_ref());
    let chips = summary.map(|s| {
        let tone = match s.state {
            SessionState::Failed => ChipTone::Danger,
            SessionState::AwaitingApproval => ChipTone::Warning,
            SessionState::Completed => ChipTone::Success,
            _ => ChipTone::Neutral,
        };
        row()
            .key("run-chips")
            .gap(t.layout.space.xxs)
            .center_y()
            .child(
                Chip::new("run-state", state_words(s.state))
                    .tone(tone)
                    .size_class(size)
                    .build(t),
            )
            .child(
                Chip::new("run-mode", mode_words(s.mode))
                    .size_class(size)
                    .build(t),
            )
    });
    Some(
        row()
            .key("run-header")
            .w_full()
            .gap(t.layout.space.xs)
            .center_y()
            .shrink()
            .min_w(t.layout.space.none)
            .child(line)
            .children(chips),
    )
}
