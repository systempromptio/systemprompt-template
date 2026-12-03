//! The sessions the drawer and home list (runs and past conversations
//! together, newest first, grouped by day and narrowed by a search) and what
//! a press on them, on New chat and on home's composer does. Home is the new
//! chat: a conversation, or the agent picker, is a page pushed over it.

use chrono::{DateTime, Utc};
use systemprompt_identifiers::ContextId;
use systemprompt_screens::sidebar::{DayBucket, bucket};
use systemprompt_ui_components::theme::rune::TextEdit;
use systemprompt_ui_views::settings::SettingsSection;

use super::{Intent, PhoneState};
use crate::model::{ChatModel, SessionRow};
use crate::platform::HapticKind;
use crate::route::{Destination, Screen};

/// The day group a session is listed under, by its last update.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Day {
    Today,
    Yesterday,
    Earlier,
}

impl Day {
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Today => "day-today",
            Self::Yesterday => "day-yesterday",
            Self::Earlier => "day-earlier",
        }
    }

    // Why: core's sidebar buckets (`systemprompt_screens::sidebar`) folded to
    // the three a phone's drawer has room for.
    #[must_use]
    pub fn of(now: DateTime<Utc>, at: DateTime<Utc>) -> Self {
        match bucket(now.date_naive(), at.date_naive()) {
            DayBucket::Today => Self::Today,
            DayBucket::Yesterday => Self::Yesterday,
            DayBucket::PreviousWeek | DayBucket::PreviousMonth | DayBucket::Older => Self::Earlier,
        }
    }
}

// Why: runs and past conversations, newest first. Every phone chat is a
// `Remote` session, so it is listed by both; it is shown once, as the
// conversation, which opens its transcript.
#[must_use]
pub fn listed(s: &PhoneState) -> Vec<SessionRow> {
    let chats = |id: &ContextId| s.sessions.iter().any(|chat| chat.id == *id);
    let runs = s
        .runs
        .rows
        .iter()
        .filter(|run| !chats(&run.id))
        .map(|run| SessionRow {
            id: run.id.clone(),
            title: run.title.clone(),
            mode: run.mode.clone(),
            tone: run.tone,
            run: true,
            updated_at: run.updated_at,
            agent: run.agent.clone(),
        });
    let mut all: Vec<SessionRow> = runs.chain(s.sessions.iter().cloned()).collect();
    all.sort_by_key(|row| std::cmp::Reverse(row.updated_at));
    all
}

// Why: the rows a search keeps: those whose title or agent holds the query,
// whatever its case. An empty query keeps every row.
#[must_use]
pub fn matching(rows: Vec<SessionRow>, query: &str) -> Vec<SessionRow> {
    let needle = query.trim().to_lowercase();
    if needle.is_empty() {
        return rows;
    }
    rows.into_iter()
        .filter(|row| {
            row.title.to_lowercase().contains(&needle) || row.agent.to_lowercase().contains(&needle)
        })
        .collect()
}

// Why: rows already newest first, split where the day group changes, so each
// group is listed once and in order.
#[must_use]
pub fn grouped(rows: Vec<SessionRow>, now: DateTime<Utc>) -> Vec<(Day, Vec<SessionRow>)> {
    let mut groups: Vec<(Day, Vec<SessionRow>)> = Vec::new();
    for row in rows {
        let day = Day::of(now, row.updated_at);
        match groups.last_mut() {
            Some((last, held)) if *last == day => held.push(row),
            _ => groups.push((day, vec![row])),
        }
    }
    groups
}

impl PhoneState {
    // Why: an open conversation with `agent` and nothing in it yet, keeping
    // the agents already listed.
    fn fresh_chat(&mut self, agent: String, session: Option<ContextId>) {
        self.chat = ChatModel {
            open: true,
            agent,
            agents: std::mem::take(&mut self.chat.agents),
            session,
            ..ChatModel::default()
        };
    }

    // Why: home is the root every conversation is pushed over; choosing it
    // reads home and the agents again.
    pub fn go_home(&mut self) {
        self.routes.reset(Screen::Home);
        self.drawer.close();
        self.send(Intent::Refresh(Screen::Home));
    }

    // Why: a new chat is home with nothing open: the composer there starts it.
    pub fn new_chat(&mut self) {
        self.chat.open = false;
        self.chat.session = None;
        self.chat.tools_open.clear();
        self.go_home();
    }

    // Why: the agent picker with the past conversations, pushed over home.
    pub fn pick_agent(&mut self) {
        self.new_chat();
        self.routes.push(Screen::Chat);
        self.send(Intent::Refresh(Screen::Chat));
    }

    pub fn open_session(&mut self, row: &SessionRow) {
        self.drawer.close();
        self.search = TextEdit::new("");
        if row.run {
            self.routes.reset(Screen::Runs);
            self.open_run(row.id.clone());
        } else {
            self.fresh_chat(row.agent.clone(), Some(row.id.clone()));
            self.routes.reset(Screen::Home);
            self.routes.push(Screen::Chat);
            self.send(Intent::OpenChat(row.id.clone()));
        }
    }

    pub fn start_chat(&mut self, agent: String) {
        self.fresh_chat(agent.clone(), None);
        self.drawer.close();
        self.routes.reset(Screen::Home);
        self.routes.push(Screen::Chat);
        self.send(Intent::StartChat(agent));
    }

    // Why: home's composer: the first send promotes the draft into a
    // conversation with the first agent and pushes it. The draft stays until
    // the instance has taken it, so a failed send keeps it.
    pub fn home_send(&mut self) {
        let Some(agent) = self.chat.agents.first().cloned() else {
            return;
        };
        let text = self.composer.text.trim().to_owned();
        if text.is_empty() {
            return;
        }
        self.end_dictation();
        self.platform.haptic(HapticKind::Commit);
        self.start_chat(agent);
        self.send(Intent::ChatSend(text));
    }

    // Why: the agents the instance lists now. A form waiting on them (opened
    // before the directory answered) takes the first as its choice.
    pub fn set_agents(&mut self, agents: Vec<String>) {
        if self.start_draft.agent.is_none() {
            self.start_draft.agent = agents.first().cloned();
        }
        if self.schedule_draft.agent.is_none() {
            self.schedule_draft.agent = agents.first().cloned();
        }
        self.chat.agents = agents;
    }

    // Why: the account line's way in: Settings with the account page over it.
    pub fn open_account(&mut self) {
        self.go(Destination::Preferences);
        self.routes.push(Screen::Setting(SettingsSection::Account));
        self.follow_settings_route();
    }
}
