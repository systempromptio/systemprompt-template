//! The start form on the runs list: the agent, the mode with why it is
//! unavailable when it is, the prompt, and a repository to check out. A
//! repository address with a credential in it is refused on the form; the
//! instance's answer shows under it, with the started run one press away.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::grouped::{self, GroupedCard, GroupedRow};
use systemprompt_ui_components::notice::{Callout, CalloutTone};
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::rune::{El, row};

use super::super::{Ctx, control, touch};
use super::form;
use crate::model::StartOutcome;
use crate::state::PhoneState;

const ADDRESS_FAULT: &str =
    "Remove the user name or password from the address. A run never carries sign-in details.";

fn mode(c: &Ctx<'_>, s: &PhoneState) -> El {
    let (meta, words) = match &s.runs.start_blocked {
        Some(why) => (
            "Unavailable".to_owned(),
            format!("Mode: Remote, unavailable. {why}"),
        ),
        None => (
            "Remote".to_owned(),
            "Mode: Remote, on the instance".to_owned(),
        ),
    };
    let mut entry = GroupedRow::new("start-mode", "Mode")
        .meta(meta)
        .label(words);
    if let Some(why) = &s.runs.start_blocked {
        entry = entry.subtitle(why.clone());
    }
    GroupedCard::new("start-mode-card", grouped::inset(c.t, None))
        .rows([entry.build(c.t)])
        .build(c.t)
}

fn outcome(c: &Ctx<'_>, s: &PhoneState) -> Option<El> {
    if !s.start_draft.asked || s.runs.starting {
        return None;
    }
    match s.runs.started.as_ref()? {
        StartOutcome::Started { .. } => Some(
            Callout::new(
                "start-started",
                CalloutTone::Info,
                "The run started",
                "It runs on the instance; its log streams as it goes.",
            )
            .action("Open run", PhoneState::open_started)
            .size_class(c.size)
            .build(c.t),
        ),
        StartOutcome::Refused { why } => Some(
            Callout::new(
                "start-refused",
                CalloutTone::Danger,
                "The instance refused the run",
                why.clone(),
            )
            .size_class(c.size)
            .build(c.t),
        ),
    }
}

fn actions(c: &Ctx<'_>, s: &PhoneState) -> El {
    let sending = s.start_draft.asked && s.runs.starting;
    let blocked = s.runs.start_blocked.is_some();
    row()
        .key("start-actions")
        .w_full()
        .gap(c.t.layout.space.sm)
        .child(touch(
            ButtonProps::new("start-send", "Start run")
                .size(control(c.size))
                .kind(ButtonKind::Primary)
                .busy(sending)
                .disabled(sending || blocked)
                .view(c.t, PhoneState::start_run),
            c,
        ))
        .child(touch(
            ButtonProps::new("start-close", "Close")
                .size(control(c.size))
                .kind(ButtonKind::Ghost)
                .view(c.t, PhoneState::close_start),
            c,
        ))
}

pub fn start_form(c: &Ctx<'_>, s: &PhoneState) -> Vec<El> {
    let t = c.t;
    let draft = &s.start_draft;
    let fault = draft.address_fault.then(|| ADDRESS_FAULT.to_owned());
    let mut out = vec![
        grouped::section_label(t, "start-heading", "Start a run"),
        form::agents(
            c,
            s,
            "start",
            draft.agent.as_deref(),
            PhoneState::pick_start_agent,
        ),
        mode(c, s),
        TextFieldProps::new("start-prompt", "Prompt")
            .placeholder("What should the agent do?")
            .view(t, &draft.prompt, |s: &mut PhoneState| {
                &mut s.start_draft.prompt
            }),
        TextFieldProps::new("start-repository", "Repository")
            .placeholder("https://github.com/acme/app")
            .hint("Optional. The run checks it out first.")
            .error(fault)
            .view(t, &draft.repository, |s: &mut PhoneState| {
                &mut s.start_draft.repository
            }),
        TextFieldProps::new("start-ref", "Branch or tag")
            .placeholder("main")
            .view(t, &draft.git_ref, |s: &mut PhoneState| {
                &mut s.start_draft.git_ref
            }),
    ];
    out.extend(outcome(c, s));
    out.push(actions(c, s));
    out
}
