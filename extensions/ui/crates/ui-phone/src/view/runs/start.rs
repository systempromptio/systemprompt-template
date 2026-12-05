//! The start form, its own page pushed over the runs list: the agent, the mode
//! with why it is unavailable when it is, the prompt, and a repository to check
//! out.
//!
//! A repository address with a credential in it is refused on the form, and so
//! is a start the instance refuses, the draft kept; a start the instance takes
//! pops back to the list, which shows it.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::grouped::{self, GroupedCard, GroupedRow};
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::notice::{Callout, CalloutTone};
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::rune::El;

use super::super::states::scroll_page;
use super::super::{Ctx, control, touch};
use super::form;
use super::words::PhoneRunsWords as W;
use crate::bind::run_words::RunWords;
use crate::model::StartOutcome;
use crate::state::PhoneState;

fn mode(c: &Ctx<'_>, s: &PhoneState) -> El {
    let (meta, words) = s.runs.start_blocked.as_ref().map_or_else(
        || {
            (
                RunWords::ModeRemote.text(c.locale).to_owned(),
                W::ModeRemote.text(c.locale).to_owned(),
            )
        },
        |why| {
            (
                W::Unavailable.text(c.locale).to_owned(),
                W::ModeUnavailable.say(c.locale, &[("why", why)]),
            )
        },
    );
    let mut entry = GroupedRow::new("start-mode", W::Mode.text(c.locale))
        .meta(meta)
        .label(words);
    if let Some(why) = &s.runs.start_blocked {
        entry = entry.subtitle(why.clone());
    }
    GroupedCard::new("start-mode-card", grouped::inset(c.t, None))
        .rows([entry.build(c.t)])
        .build(c.t)
}

// Why: the list shows a start the instance took (the form has popped by
// then); only a refusal is said here, over the draft it kept.
fn outcome(c: &Ctx<'_>, s: &PhoneState) -> Option<El> {
    if !s.start_draft.asked || s.runs.starting {
        return None;
    }
    let Some(StartOutcome::Refused { why }) = s.runs.started.as_ref() else {
        return None;
    };
    Some(
        Callout::new(
            "start-refused",
            CalloutTone::Danger,
            W::StartRefused.text(c.locale),
            why.clone(),
        )
        .size_class(c.size)
        .build(c.t),
    )
}

fn send(c: &Ctx<'_>, s: &PhoneState) -> El {
    let sending = s.start_draft.asked && s.runs.starting;
    let blocked = s.runs.start_blocked.is_some();
    touch(
        ButtonProps::new("start-send", W::StartRun.text(c.locale))
            .size(control(c.size))
            .kind(ButtonKind::Primary)
            .busy(sending)
            .disabled(sending || blocked)
            .view(c.t, PhoneState::start_run),
        c,
    )
}

pub(crate) fn start(c: &Ctx<'_>, s: &PhoneState) -> El {
    let t = c.t;
    let draft = &s.start_draft;
    let fault = draft
        .address_fault
        .then(|| W::AddressFault.text(c.locale).to_owned());
    let mut children = vec![
        grouped::section_label(t, "start-agent-heading", W::Agent.text(c.locale)),
        form::agents(
            c,
            s,
            "start",
            draft.agent.as_deref(),
            PhoneState::pick_start_agent,
        ),
        mode(c, s),
        TextFieldProps::new("start-prompt", W::Prompt.text(c.locale))
            .placeholder(W::PromptHint.text(c.locale))
            .view(t, &draft.prompt, |s: &mut PhoneState| {
                &mut s.start_draft.prompt
            }),
        TextFieldProps::new("start-repository", W::Repository.text(c.locale))
            .placeholder("https://github.com/acme/app")
            .hint(W::RepositoryHint.text(c.locale))
            .error(fault)
            .view(t, &draft.repository, |s: &mut PhoneState| {
                &mut s.start_draft.repository
            }),
        TextFieldProps::new("start-ref", W::BranchOrTag.text(c.locale))
            .placeholder("main")
            .view(t, &draft.git_ref, |s: &mut PhoneState| {
                &mut s.start_draft.git_ref
            }),
    ];
    children.extend(outcome(c, s));
    children.push(send(c, s));
    scroll_page(c, s, "start-run", W::StartARun.text(c.locale), children)
}
