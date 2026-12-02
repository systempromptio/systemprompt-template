//! The sheet that starts a run: the agent (one chip each, the chosen one
//! selected), the mode it runs in with why the instance will not run it,
//! the prompt, and an optional repository to check out. Start is the one
//! filled action, busy while the start is in flight; a refused address, a
//! refusal and the run just started each say so on the sheet, the last with
//! the way to it. The cancel confirmation is a card with Keep running and
//! the danger action.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::chip::{Chip, ChipSize};
use systemprompt_ui_components::notice::{Callout, CalloutTone, InlineNotice};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::surface::{Elevation, Surface};
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, TextEdit, col, row};
use systemprompt_ui_components::typography;

use super::page::{Look, button};
use super::{CancelIntent, CancelModel, StartIntent, StartMode, StartModel, StartPhase, strings};
use crate::governance::{muted_line, touch_height};

/// The sheet's text fields, lent each frame, and where its presses go.
#[derive(Debug)]
pub struct StartFields<'a, S> {
    pub prompt: &'a TextEdit,
    pub repository: &'a TextEdit,
    pub git_ref: &'a TextEdit,
    pub prompt_lens: fn(&mut S) -> &mut TextEdit,
    pub repository_lens: fn(&mut S) -> &mut TextEdit,
    pub git_ref_lens: fn(&mut S) -> &mut TextEdit,
    pub send: fn(&mut S, StartIntent),
}

impl<S> Clone for StartFields<'_, S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S> Copy for StartFields<'_, S> {}

fn agents<S: 'static>(
    t: &Tokens,
    model: &StartModel,
    size: SizeClass,
    send: fn(&mut S, StartIntent),
) -> El {
    row()
        .key("start-agents")
        .role("radiogroup")
        .label(strings::AGENT)
        .w_full()
        .gap(t.layout.space.xs)
        .flex_wrap()
        .children(model.agents.iter().enumerate().map(|(i, name)| {
            Chip::new(format!("start-agent-{i}"), name.clone())
                .size(ChipSize::Md)
                .size_class(size)
                .selected(model.agent == Some(i))
                .on_press(move |state: &mut S| send(state, StartIntent::PickAgent(i)))
                .build(t)
        }))
}

fn mode(t: &Tokens, mode: &StartMode, size: SizeClass) -> El {
    let words = match mode {
        StartMode::Checking => strings::MODE_CHECKING.to_owned(),
        StartMode::Available => strings::MODE_REMOTE.to_owned(),
        StartMode::Unavailable { reason } => reason.clone(),
    };
    col()
        .key("start-mode")
        .w_full()
        .gap(t.layout.space.xxs)
        .child(typography::meta(t, size, strings::MODE).key("start-mode-label"))
        .child(
            typography::body(t, size, words.clone())
                .key("start-mode-value")
                .role("text")
                .label(format!("{}: {words}", strings::MODE))
                .busy(matches!(mode, StartMode::Checking))
                .wrap(),
        )
}

fn outcome<S: 'static>(
    t: &Tokens,
    phase: &StartPhase,
    size: SizeClass,
    send: fn(&mut S, StartIntent),
) -> Option<El> {
    let el = match phase {
        StartPhase::Editing | StartPhase::Starting => return None,
        StartPhase::AddressFault => InlineNotice::new("start-address", strings::ADDRESS_FAULT)
            .size_class(size)
            .build(t),
        StartPhase::Refused { cause } => InlineNotice::new("start-refused", cause.clone())
            .size_class(size)
            .build(t),
        StartPhase::Started { title } => {
            InlineNotice::new("start-started", strings::started(title))
                .size_class(size)
                .action(strings::OPEN_RUN, move |state: &mut S| {
                    send(state, StartIntent::OpenStarted);
                })
                .build(t)
        },
    };
    Some(el.live_region(LiveRegion::Polite))
}

pub fn start_sheet<S: 'static>(
    t: &Tokens,
    model: &StartModel,
    fields: StartFields<'_, S>,
    size: SizeClass,
) -> El {
    let s = &t.layout.space;
    let send = fields.send;
    let unavailable = matches!(model.mode, StartMode::Unavailable { .. });
    let starting = model.phase == StartPhase::Starting;
    let ready = model.agent.is_some() && !fields.prompt.text.trim().is_empty();
    let look = Look {
        kind: ButtonKind::Primary,
        disabled: unavailable || !ready,
        busy: starting,
    };
    let label = if starting {
        strings::STARTING
    } else {
        strings::START_ACTION
    };
    let start = button(t, ("start-run", label), look, size, move |state: &mut S| {
        send(state, StartIntent::Start);
    });
    let mut body = col()
        .key("start-body")
        .role("region")
        .label(strings::START)
        .w_full()
        .gap(s.md)
        .child(
            typography::section_title(t, size, strings::START)
                .key("start-heading")
                .role("heading")
                .level(1)
                .focusable(true),
        )
        .child(typography::meta(t, size, strings::AGENT).key("start-agent-label"))
        .child(agents(t, model, size, send))
        .child(mode(t, &model.mode, size))
        .child(
            TextFieldProps::new("start-prompt", strings::PROMPT)
                .disabled(starting)
                .view(t, fields.prompt, fields.prompt_lens),
        )
        .child(
            TextFieldProps::new("start-repository", strings::REPOSITORY)
                .hint(strings::REPOSITORY_HINT)
                .error(
                    (model.phase == StartPhase::AddressFault)
                        .then(|| strings::ADDRESS_FAULT.to_owned()),
                )
                .disabled(starting)
                .view(t, fields.repository, fields.repository_lens),
        )
        .child(
            TextFieldProps::new("start-git-ref", strings::GIT_REF)
                .disabled(starting)
                .view(t, fields.git_ref, fields.git_ref_lens),
        );
    if model.agent.is_none() && !model.agents.is_empty() {
        body = body.child(muted_line(t, "start-no-agent", strings::NO_AGENT, size));
    }
    body = body.children(outcome(t, &model.phase, size, send)).child(
        row()
            .key("start-actions")
            .w_full()
            .min_h(touch_height(t, size))
            .justify_end()
            .child(start),
    );
    col()
        .key("start")
        .w_full()
        .h_full()
        .py(s.lg)
        .fill(t.kit.c.layer_01)
        .child(crate::look::column("start-column", body))
}

pub fn cancel_card<S: 'static>(
    t: &Tokens,
    model: &CancelModel,
    size: SizeClass,
    send: fn(&mut S, CancelIntent),
) -> El {
    let s = &t.layout.space;
    let busy = model.cancelling;
    let keep_look = Look {
        disabled: busy,
        ..Look::of(ButtonKind::Secondary)
    };
    let keep = button(
        t,
        ("cancel-keep", strings::KEEP),
        keep_look,
        size,
        move |state: &mut S| {
            send(state, CancelIntent::Keep);
        },
    );
    let label = if busy {
        strings::CANCELLING
    } else {
        strings::CANCEL_RUN
    };
    let confirm_look = Look {
        busy,
        ..Look::of(ButtonKind::Danger)
    };
    let confirm = button(
        t,
        ("cancel-confirm", label),
        confirm_look,
        size,
        move |state: &mut S| {
            send(state, CancelIntent::Confirm);
        },
    );
    let mut surface = Surface::new("cancel-card")
        .elevation(Elevation::Raised)
        .label(strings::CANCEL_TITLE)
        .child(
            typography::item_title(t, size, strings::CANCEL_TITLE)
                .key("cancel-title")
                .role("heading")
                .level(2),
        )
        .child(
            typography::body(t, size, strings::CANCEL_BODY)
                .key("cancel-body")
                .wrap(),
        );
    if let Some(cause) = &model.fault {
        surface = surface.child(
            Callout::new(
                "cancel-refused",
                CalloutTone::Warning,
                strings::CANCEL_RUN,
                cause.clone(),
            )
            .size_class(size)
            .build(t),
        );
    }
    surface
        .child(
            row()
                .key("cancel-actions")
                .w_full()
                .gap(s.sm)
                .justify_end()
                .child(keep)
                .child(confirm),
        )
        .build(t)
        .w_full()
        .busy(model.cancelling)
        .live_region(LiveRegion::Polite)
}
