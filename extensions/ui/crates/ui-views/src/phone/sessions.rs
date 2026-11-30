//! The drawer's session list: runs and past conversations are both
//! sessions, so they are one list, newest first and grouped by day, each
//! row with its mode, whether it runs, its approvals waiting and a failure.
//! A session listed by both is one row. Its filter (state and mode) is the
//! run list's, and while one is set a conversation the runs do not list is
//! left out. The list says it is loading, empty, filtered to nothing,
//! failed (with Retry) or kept after a failed refresh, and its last row
//! loads the next page of either. A row opens the conversation, or the run.

use chrono::{DateTime, Utc};
use systemprompt_mobile::{ConversationStatus, ExecutionMode, Feature, FeaturePhase, SessionState};
use systemprompt_screens::governance::Ago;
use systemprompt_screens::sidebar::{
    DayBucket, EmptyList, RowNotice, SessionEntry, SidebarModel, SidebarRow, bucket,
};
use systemprompt_screens::store::SessionId;

use super::chat::{ChatAsk, ChatPage, cause, page_of as chat_page, past_route};
use super::phase::page_load;
use super::runs::{RunPage, RunsAsk, page_of as run_page, run_route};
use super::{PhoneShell, Route, chat_flow, runs_flow};
use crate::frame::{ListExtras, MoreRows};
use crate::governance::PageLoad;

// Why: one session as the list draws it, from either source.
struct Listed {
    context: String,
    title: String,
    mode: Option<ExecutionMode>,
    busy: bool,
    failed: bool,
    pending: u32,
    updated: DateTime<Utc>,
    chat: bool,
}

const fn conversation_busy(status: ConversationStatus) -> bool {
    matches!(
        status,
        ConversationStatus::Running | ConversationStatus::AwaitingApproval
    )
}

fn filtered(shell: &PhoneShell) -> bool {
    shell
        .runs
        .list
        .as_ref()
        .is_some_and(|l| !l.filter.states.is_empty() || !l.filter.modes.is_empty())
}

fn listed(shell: &PhoneShell) -> Vec<Listed> {
    let mut out: Vec<Listed> = Vec::new();
    for run in shell.runs.list.iter().flat_map(|l| l.runs.iter()) {
        out.push(Listed {
            context: run.context_id.as_str().to_owned(),
            title: run.title.clone(),
            mode: Some(run.mode),
            busy: matches!(
                run.state,
                SessionState::Running | SessionState::AwaitingApproval
            ),
            failed: run.state == SessionState::Failed,
            pending: run.pending_approvals,
            updated: run.updated_at,
            chat: false,
        });
    }
    let only_runs = filtered(shell);
    for past in shell
        .chat
        .history
        .iter()
        .flat_map(|h| h.conversations.iter())
    {
        let context = past.context_id.as_str();
        if let Some(held) = out.iter_mut().find(|l| l.context == context) {
            held.chat = true;
            continue;
        }
        if only_runs {
            continue;
        }
        out.push(Listed {
            context: context.to_owned(),
            title: past.title.clone(),
            mode: None,
            busy: conversation_busy(past.status),
            failed: past.status == ConversationStatus::Failed,
            pending: past.pending_approvals,
            updated: past.updated_at,
            chat: true,
        });
    }
    out.sort_by(|a, b| b.updated.cmp(&a.updated));
    out
}

fn open_context(shell: &PhoneShell) -> Option<String> {
    let top = shell.stack.top()?;
    match (chat_page(top), run_page(top)) {
        (Some(ChatPage::Past(context)), _)
        | (_, Some(RunPage::Run(context) | RunPage::Outputs(context))) => Some(context),
        _ => None,
    }
}

/// The list as the drawer draws it, what it shows beyond core's rows, and
/// the cause when it could not be read at all.
pub struct Drawn {
    pub model: SidebarModel,
    pub extras: ListExtras<PhoneShell>,
    pub failed: Option<String>,
}

fn phases(shell: &PhoneShell) -> Vec<(Option<&FeaturePhase>, std::time::SystemTime)> {
    let admitted = &shell.session.admitted;
    let mut out = Vec::new();
    if admitted.contains(&Feature::Runs) {
        let at = shell.runs.list_at.unwrap_or(std::time::UNIX_EPOCH);
        out.push((shell.runs.list.as_ref().map(|l| &l.phase), at));
    }
    if admitted.contains(&Feature::Chat) {
        let at = shell.chat.history_at.unwrap_or(std::time::UNIX_EPOCH);
        out.push((shell.chat.history.as_ref().map(|h| &h.phase), at));
    }
    out
}

#[must_use]
pub fn drawn(shell: &PhoneShell, today: chrono::NaiveDate) -> Drawn {
    let rows = listed(shell);
    let loads: Vec<PageLoad> = phases(shell)
        .into_iter()
        .map(|(phase, at)| phase.map_or(PageLoad::Loading, |p| page_load(p, at, cause)))
        .collect();
    let stale: Option<(Ago, String)> = loads.iter().find_map(|l| match l {
        PageLoad::Stale { since, cause } => Some((*since, cause.clone())),
        _ => None,
    });
    let more_runs = shell.runs.list.as_ref().is_some_and(|l| l.has_next_page);
    let more_chat = !filtered(shell) && shell.chat.history.as_ref().is_some_and(|h| h.has_more);
    let mut extras = ListExtras {
        stale,
        more: (more_runs || more_chat).then_some(MoreRows::Ready),
        load_more: Some(load_more),
        ..ListExtras::default()
    };
    if rows.is_empty() {
        let loading = loads.iter().any(|l| *l == PageLoad::Loading);
        let failed = loads.iter().find_map(|l| match l {
            PageLoad::Failed { cause } => Some(cause.clone()),
            _ => None,
        });
        let why = match (loading, filtered(shell)) {
            (true, _) => EmptyList::Loading,
            (false, true) => EmptyList::NoMatches,
            (false, false) => EmptyList::NoSessions,
        };
        let failed = failed
            .filter(|_| !loading && loads.iter().all(|l| matches!(l, PageLoad::Failed { .. })));
        return Drawn {
            model: SidebarModel::Empty(why),
            extras,
            failed,
        };
    }
    let open = open_context(shell);
    let mut model = Vec::new();
    let mut day: Option<DayBucket> = None;
    for item in rows {
        let Some(id) = super::transcript_fold::session_id(&item.context) else {
            continue;
        };
        let at = bucket(today, item.updated.date_naive());
        if day != Some(at) {
            day = Some(at);
            model.push(SidebarRow::Header(at));
        }
        if item.pending > 0 {
            extras.pending.insert(id.clone(), item.pending);
        }
        model.push(SidebarRow::Session(SessionEntry {
            selected: open.as_deref() == Some(item.context.as_str()),
            title: Some(item.title.trim().to_owned()).filter(|t| !t.is_empty()),
            depth: 0,
            has_children: false,
            expanded: false,
            busy: item.busy,
            last_activity: Some(item.updated.timestamp_millis()),
            notice: item.failed.then_some(RowNotice::Failed),
            mode: item.mode,
            id,
        }));
    }
    Drawn {
        model: SidebarModel::Rows(model),
        extras,
        failed: None,
    }
}

/// Opens the session a row names: its conversation when it is one, else
/// its run.
pub fn select(shell: &mut PhoneShell, id: &SessionId) {
    let found = listed(shell)
        .into_iter()
        .find(|l| super::transcript_fold::session_id(&l.context).as_ref() == Some(id));
    let Some(item) = found else {
        return;
    };
    let route: Route = if item.chat {
        past_route(&item.context)
    } else {
        run_route(&item.context)
    };
    // Why: a session opened from the drawer stands on home, so Back from
    // it is home again.
    shell.stack.home();
    shell.stack.push(route);
    shell.drawer.close();
}

pub fn retry(shell: &mut PhoneShell) {
    if shell.session.admitted.contains(&Feature::Runs) {
        runs_flow::ask(shell, RunsAsk::Refresh);
    }
    if shell.session.admitted.contains(&Feature::Chat) {
        chat_flow::ask(shell, ChatAsk::RefreshHistory);
    }
}

fn load_more(shell: &mut PhoneShell) {
    if shell.runs.list.as_ref().is_some_and(|l| l.has_next_page) {
        runs_flow::ask(shell, RunsAsk::NextPage);
    }
    if !filtered(shell) && shell.chat.history.as_ref().is_some_and(|h| h.has_more) {
        chat_flow::ask(shell, ChatAsk::NextHistory);
    }
}
