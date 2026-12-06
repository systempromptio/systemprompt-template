//! The pages for what the instance offers: the models and agents (each a
//! list of choices, the default one checked), the MCP servers, which are
//! read here and say so, and the policy with its approval default.

use systemprompt_ui_components::grouped::GroupedRow;
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::El;
use systemprompt_ui_sections::settings::{
    ApprovalDefault, Change, PolicyFacts, RunsOn, ServerRow, ServerState, SettingsState,
};

use super::Send;
use super::parts::{ChoiceRow, Group, choice, fact, held, said, set};
use super::words::PageWords;

fn empty(t: &Tokens, state: &SettingsState, words: PageWords) -> Vec<El> {
    let row = said(t, "none", "status", words.text(state.locale).to_owned());
    vec![Group::new("none", vec![row]).draw(t)]
}

pub(super) fn models<S: 'static>(t: &Tokens, state: &SettingsState, send: Send<S>) -> Vec<El> {
    let l = state.locale;
    held(t, state, &state.models, send, |models| {
        if models.rows.is_empty() {
            return empty(t, state, PageWords::NoModelsOffered);
        }
        let rows = models
            .rows
            .iter()
            .map(|model| {
                let row = ChoiceRow {
                    key: format!("model-{}", model.id),
                    title: &model.name,
                    about: Some(&model.provider),
                    chosen: models.default.as_ref() == Some(&model.id),
                };
                choice(t, l, &row, set(send, Change::Model(Some(model.id.clone()))))
            })
            .collect();
        vec![
            Group::new("models", rows)
                .header(PageWords::DefaultModel.text(l))
                .note(PageWords::DefaultModelNote.text(l))
                .draw(t),
        ]
    })
}

pub(super) fn agents<S: 'static>(t: &Tokens, state: &SettingsState, send: Send<S>) -> Vec<El> {
    let l = state.locale;
    held(t, state, &state.agents, send, |agents| {
        if agents.rows.is_empty() {
            return empty(t, state, PageWords::NoAgentsOffered);
        }
        let rows = agents
            .rows
            .iter()
            .map(|agent| {
                let row = ChoiceRow {
                    key: format!("agent-{}", agent.id),
                    title: &agent.name,
                    about: agent.about.as_deref(),
                    chosen: agents.default.as_ref() == Some(&agent.id),
                };
                choice(t, l, &row, set(send, Change::Agent(Some(agent.id.clone()))))
            })
            .collect();
        vec![
            Group::new("agents", rows)
                .header(PageWords::Agents.text(l))
                .note(PageWords::AgentsNote.text(l))
                .draw(t),
        ]
    })
}

fn server_state(state: &SettingsState, server: &ServerRow) -> String {
    let l = state.locale;
    match &server.state {
        ServerState::Connecting => PageWords::Connecting.text(l).to_owned(),
        ServerState::Connected { tools } => {
            let words = if *tools == 1 {
                PageWords::ToolOne
            } else {
                PageWords::ToolOther
            };
            words.say(l, &[("count", &tools.to_string())])
        },
        ServerState::Failed { cause } => PageWords::CouldNotStart.say(l, &[("cause", cause)]),
        ServerState::NeedsSignIn => PageWords::NeedsSignIn.text(l).to_owned(),
        ServerState::Off => PageWords::TurnedOff.text(l).to_owned(),
    }
}

fn server(t: &Tokens, state: &SettingsState, server: &ServerRow) -> El {
    let runs = match server.runs {
        RunsOn::Instance => PageWords::OnInstance,
        RunsOn::Device => PageWords::OnDevice,
    };
    GroupedRow::new(format!("server-{}", server.id), server.name.clone())
        .subtitle(server_state(state, server))
        .meta(runs.text(state.locale))
        .build(t)
}

pub(super) fn servers<S: 'static>(t: &Tokens, state: &SettingsState, send: Send<S>) -> Vec<El> {
    let l = state.locale;
    held(t, state, &state.servers, send, |servers| {
        if servers.is_empty() {
            return empty(t, state, PageWords::NoServersOffered);
        }
        let rows = servers.iter().map(|row| server(t, state, row)).collect();
        vec![
            Group::new("servers", rows)
                .header(PageWords::Servers.text(l))
                .note(PageWords::ServersNote.say(l, &[("device", state.device.name(l))]))
                .draw(t),
        ]
    })
}

const fn approval(choice: ApprovalDefault) -> (PageWords, &'static str) {
    match choice {
        ApprovalDefault::Ask => (PageWords::ApprovalAsk, "ask"),
        ApprovalDefault::Allow => (PageWords::ApprovalAllow, "allow"),
        ApprovalDefault::Deny => (PageWords::ApprovalDeny, "deny"),
    }
}

fn policy_groups<S: 'static>(
    t: &Tokens,
    state: &SettingsState,
    policy: &PolicyFacts,
    send: Send<S>,
) -> Vec<El> {
    let l = state.locale;
    let w = |word: PageWords| word.text(l);
    let mut facts = vec![fact(t, l, "set-by", w(PageWords::SetBy), &policy.by)];
    if let Some(rules) = policy.rules {
        facts.push(fact(t, l, "rules", w(PageWords::Rules), &rules.to_string()));
    }
    let device = [("device", state.device.name(l))];
    let about = Group::new("policy", facts)
        .header(w(PageWords::Policy))
        .note(PageWords::PolicyNote.say(l, &device))
        .draw(t);
    let Some(held) = policy.approval else {
        let unknown = said(
            t,
            "unknown",
            "status",
            PageWords::ApprovalUnknown.say(l, &device),
        );
        let group = Group::new("approval", vec![unknown]).header(w(PageWords::ApprovalHeader));
        return vec![about, group.draw(t)];
    };
    let choices = ApprovalDefault::ALL
        .into_iter()
        .map(|option| {
            let (words, id) = approval(option);
            let row = ChoiceRow {
                key: format!("approval-{id}"),
                title: w(words),
                about: None,
                chosen: held == option,
            };
            choice(t, l, &row, set(send, Change::Approval(option)))
        })
        .collect();
    vec![
        about,
        Group::new("approval", choices)
            .header(w(PageWords::ApprovalHeader))
            .note(w(PageWords::ApprovalNote))
            .draw(t),
    ]
}

pub(super) fn policy<S: 'static>(t: &Tokens, state: &SettingsState, send: Send<S>) -> Vec<El> {
    held(t, state, &state.policy, send, |policy| {
        policy_groups(t, state, policy, send)
    })
}
