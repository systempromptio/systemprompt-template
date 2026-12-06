//! The plans dock over the composer: the first pending decision not put
//! away, its plan, whom it is for and the phase it holds, "1 of N" when
//! more wait, a press per option, an answer of the person's own with Send,
//! Later, the failure of the last send, and where the answer will be kept.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::chip::{Chip, ChipTone};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::notice::InlineNotice;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, TextEdit, col, row};
use systemprompt_ui_components::typography;

use super::PlanOption;
use super::look::press;
use super::words::PlanWords as W;
use crate::transcript::RowRef;

pub const PLAN_DOCK_KEY: &str = "plan-dock";

/// The decision the dock asks, with its plan's title.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanDockQuestion {
    pub key: RowRef,
    pub plan: String,
    pub question: String,
    pub to: Option<String>,
    pub blocks: Option<String>,
    pub options: Vec<PlanOption>,
    pub file: String,
}

/// Sending an answer: one at a time, a failure kept until another try.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum PlanAnswerState {
    #[default]
    Idle,
    Sending,
    Failed {
        reason: String,
    },
    Stale,
}

/// The plans dock's state: the decision shown and how many more wait.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PlanDockModel {
    pub current: Option<PlanDockQuestion>,
    pub more: usize,
    pub answer: PlanAnswerState,
    pub locale: Locale,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanDockIntent {
    Pick(usize),
    Send,
    Later,
    Retry,
}

/// What the dock borrows each frame: the answer field and where presses go.
#[derive(Debug)]
pub struct PlanDockHost<'a, S> {
    pub own: &'a TextEdit,
    pub own_lens: fn(&mut S) -> &mut TextEdit,
    pub send: fn(&mut S, PlanDockIntent),
}

fn header(t: &Tokens, model: &PlanDockModel, asked: &PlanDockQuestion, size: SizeClass) -> El {
    let l = model.locale;
    let mut line = row()
        .key("plan-dock-head")
        .w_full()
        .gap(t.layout.space.xs)
        .center_y()
        .flex_wrap()
        .child(
            typography::meta(
                t,
                size,
                W::DockPlan.say(l, &[("plan", asked.plan.as_str())]),
            )
            .key("plan-dock-plan")
            .grow(1.0),
        );
    if let Some(phase) = &asked.blocks {
        line = line.child(
            Chip::new(
                "plan-dock-blocks",
                W::DockBlocks.say(l, &[("phase", phase.as_str())]),
            )
            .tone(ChipTone::Danger)
            .size_class(size)
            .build(t),
        );
    }
    if model.more > 0 {
        let total = (model.more + 1).to_string();
        let said = W::DockPosition.say(l, &[("index", "1"), ("total", &total)]);
        line = line.child(typography::caption(t, size, said).key("plan-dock-position"));
    }
    line
}

fn options<S: 'static>(
    t: &Tokens,
    model: &PlanDockModel,
    asked: &PlanDockQuestion,
    (size, send, sending): (SizeClass, fn(&mut S, PlanDockIntent), bool),
) -> El {
    let l = model.locale;
    row()
        .key("plan-dock-options")
        .role("group")
        .label(W::DockOptions.text(l))
        .w_full()
        .gap(t.layout.space.xs)
        .flex_wrap()
        .children(asked.options.iter().enumerate().map(|(i, option)| {
            press(
                t,
                (
                    &format!("plan-dock-option-{i}"),
                    option.label.as_str(),
                    ButtonKind::Secondary,
                ),
                (sending, false),
                size,
                (send, PlanDockIntent::Pick(i)),
            )
        }))
}

fn footer<S: 'static>(
    t: &Tokens,
    model: &PlanDockModel,
    asked: &PlanDockQuestion,
    host: &PlanDockHost<'_, S>,
    size: SizeClass,
) -> El {
    let l = model.locale;
    let sending = model.answer == PlanAnswerState::Sending;
    let empty = host.own.text.trim().is_empty();
    col()
        .key("plan-dock-footer")
        .w_full()
        .gap(t.layout.space.xs)
        .child(
            typography::caption(
                t,
                size,
                W::DockFooter.say(l, &[("file", asked.file.as_str())]),
            )
            .key("plan-dock-file")
            .wrap(),
        )
        .child(
            row()
                .w_full()
                .gap(t.layout.space.xs)
                .justify_end()
                .child(press(
                    t,
                    ("plan-dock-later", W::DockLater.text(l), ButtonKind::Ghost),
                    (sending, false),
                    size,
                    (host.send, PlanDockIntent::Later),
                ))
                .child(press(
                    t,
                    ("plan-dock-send", W::DockSend.text(l), ButtonKind::Primary),
                    (empty, sending),
                    size,
                    (host.send, PlanDockIntent::Send),
                )),
        )
}

#[must_use]
pub fn plan_dock<S: 'static>(
    t: &Tokens,
    model: &PlanDockModel,
    host: &PlanDockHost<'_, S>,
    size: SizeClass,
) -> Option<El> {
    let asked = model.current.as_ref()?;
    let l = model.locale;
    let sending = model.answer == PlanAnswerState::Sending;
    let mut card = col()
        .key(PLAN_DOCK_KEY)
        .role("group")
        .label(asked.question.clone())
        .busy(sending)
        .w_full()
        .gap(t.layout.space.sm)
        .child(header(t, model, asked, size))
        .child(
            typography::body_strong(t, size, asked.question.clone())
                .key("plan-dock-question")
                .wrap(),
        );
    if let Some(to) = &asked.to {
        card = card.child(
            typography::meta(t, size, W::DockTo.say(l, &[("name", to.as_str())]))
                .key("plan-dock-to"),
        );
    }
    if !asked.options.is_empty() {
        card = card.child(options(t, model, asked, (size, host.send, sending)));
    }
    card = card.child(
        TextFieldProps::new("plan-dock-own", W::DockOwn.text(l))
            .placeholder(W::DockOwn.text(l))
            .disabled(sending)
            .view(t, host.own, host.own_lens),
    );
    if let PlanAnswerState::Failed { reason } = &model.answer {
        let said = W::DockFailed.say(l, &[("reason", reason.as_str())]);
        card = card
            .child(
                InlineNotice::new("plan-dock-failed", said)
                    .size_class(size)
                    .build(t)
                    .live_region(LiveRegion::Assertive),
            )
            .child(press(
                t,
                (
                    "plan-dock-retry",
                    W::DockRetry.text(l),
                    ButtonKind::Secondary,
                ),
                (false, false),
                size,
                (host.send, PlanDockIntent::Retry),
            ));
    }
    if model.answer == PlanAnswerState::Stale {
        card = card.child(
            InlineNotice::new("plan-dock-stale", W::DockStale.text(l))
                .size_class(size)
                .build(t)
                .live_region(LiveRegion::Assertive),
        );
    }
    Some(card.child(footer(t, model, asked, host, size)))
}
