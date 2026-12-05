//! The Messages state as the views draw it.
//!
//! Titles and authors named through the directory, the four rail sections by
//! the server's class, the people and agents filtered by the search field, the
//! browse list and the new-group form.

use systemprompt_messaging_wire::{
    Access, AuthorKind, ConversationClass, ConversationKind, ConversationView, MemberKind,
    MemberRef, Visibility,
};
use systemprompt_ui_views::business::{
    AttachmentChip, BrowseRow, BrowseView, ConversationClass as RailClass, ConversationRow,
    DirectoryRow, InviteeRow, MessagesModel, NewGroupView, PartyKind, ThreadAccess, ThreadView,
    TurnBudget,
};
use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::governance::PageLoad;
use systemprompt_ui_views::transcript::RowRef;

use super::messages::{MessagesState, OpenThread};
use super::messages_names::{DirectoryEntry, Names, directory_people, member_row, same_member};
pub use super::messages_thread_lines::problem;
use super::messages_thread_lines::{lines, mark_read, mine};

const fn rail_class(class: ConversationClass) -> RailClass {
    match class {
        ConversationClass::Group => RailClass::Group,
        ConversationClass::Direct => RailClass::Direct,
        ConversationClass::Agent => RailClass::Agent,
        ConversationClass::AgentOnly => RailClass::AgentOnly,
    }
}

const fn party(class: ConversationClass) -> PartyKind {
    match class {
        ConversationClass::Group | ConversationClass::AgentOnly => PartyKind::Group,
        ConversationClass::Direct => PartyKind::Person,
        ConversationClass::Agent => PartyKind::Agent,
    }
}

fn mentions_agent(c: &ConversationView, body: &str) -> bool {
    body.split(|ch: char| {
        ch.is_whitespace() || matches!(ch, ',' | ';' | ':' | '!' | '?' | '(' | ')')
    })
    .filter_map(|token| token.strip_prefix('@'))
    .map(|name| name.trim_end_matches('.').to_lowercase())
    .any(|name| {
        c.members
            .iter()
            .any(|m| m.kind == MemberKind::Agent && m.id.as_str().to_lowercase() == name)
    })
}

fn thinking(names: Names<'_>, c: &ConversationView, t: &OpenThread) -> bool {
    let Some(last) = t.messages.iter().rev().find(|m| m.deleted_at.is_none()) else {
        return false;
    };
    if last.author_kind == AuthorKind::System || !mine(names, last) {
        return false;
    }
    c.class == ConversationClass::Agent || mentions_agent(c, &last.body)
}

fn row(names: Names<'_>, c: &ConversationView, open: bool) -> ConversationRow {
    ConversationRow {
        id: RowRef(c.id.to_string()),
        title: names.title(c),
        unread: u32::try_from(c.unread).unwrap_or(0),
        selected: open,
        kind: party(c.class),
        avatar_id: names.avatar(c),
        public: c.visibility == Visibility::Public,
    }
}

fn found(entry: &DirectoryEntry, search: &str) -> bool {
    search.is_empty()
        || entry.name.to_lowercase().contains(search)
        || entry.handle.to_lowercase().contains(search)
}

impl MessagesState {
    fn thread(
        &self,
        names: Names<'_>,
        (locale, can_attach): (Locale, bool),
        knows: &dyn Fn(&str) -> bool,
    ) -> Option<ThreadView> {
        let t = self.open.as_ref()?;
        let shown = self
            .conversations
            .iter()
            .find(|c| c.id == t.id)
            .or(t.view.as_ref());
        let member = shown.is_some_and(|c| c.access == Access::Member);
        let first = t.messages.iter().map(|m| m.seq).min();
        let mut messages = lines(names, locale, &t.messages, knows);
        if let Some(c) = shown {
            mark_read(names, c, t, &mut messages);
        }
        Some(ThreadView {
            id: RowRef(t.id.to_string()),
            known: shown.is_some(),
            problem: t.problem,
            title: shown.map_or_else(String::new, |c| names.title(c)),
            class: shown.map_or(RailClass::Group, |c| rail_class(c.class)),
            access: match shown.map(|c| c.access) {
                Some(Access::Reader) => ThreadAccess::Reader,
                _ => ThreadAccess::Member,
            },
            public: shown.is_some_and(|c| c.visibility == Visibility::Public),
            members: shown.map(|c| names.roster(c)).unwrap_or_default(),
            turns: shown.and_then(|c| c.turn_budget).map(|left| TurnBudget {
                left: u32::try_from(left).unwrap_or(0),
                spent: left <= 0,
            }),
            thinking: shown.is_some_and(|c| thinking(names, c, t)),
            load: t.load.clone(),
            messages,
            attachments: self
                .attachments
                .iter()
                .map(|(id, name)| AttachmentChip {
                    id: RowRef(id.to_string()),
                    name: name.clone(),
                })
                .collect(),
            sending: t.sending,
            can_attach,
            failed: t.failed.as_ref().map(problem),
            can_refill: shown.is_some_and(|c| c.can_refill),
            can_leave: member
                && shown.is_some_and(|c| {
                    matches!(
                        c.class,
                        ConversationClass::Group | ConversationClass::AgentOnly
                    )
                }),
            confirm_leave: self.leave_confirm,
            has_earlier: !t.exhausted && first.is_some_and(|seq| seq > 1),
            loading_earlier: t.earlier,
        })
    }

    fn dm_open_with(&self, member: &MemberRef) -> bool {
        self.open
            .as_ref()
            .and_then(|t| self.conversations.iter().find(|c| c.id == t.id))
            .is_some_and(|c| {
                c.kind == ConversationKind::Dm && c.members.iter().any(|m| same_member(m, member))
            })
    }

    fn entries(&self) -> Vec<DirectoryEntry> {
        let search = self.search.text.trim().to_lowercase();
        self.directory
            .as_ref()
            .map(directory_people)
            .unwrap_or_default()
            .into_iter()
            .filter(|e| found(e, &search))
            .collect()
    }

    fn compose_view(&self) -> Option<NewGroupView> {
        let form = self.compose.as_ref()?;
        let invitees = self
            .entries()
            .into_iter()
            .filter(|e| !form.agent_only || e.kind == PartyKind::Agent)
            .map(|e| InviteeRow {
                id: member_row(&e.member),
                checked: form.invitees.contains(&e.member),
                name: e.name,
                handle: e.handle,
                kind: e.kind,
            })
            .collect();
        Some(NewGroupView {
            public: form.public || form.agent_only,
            agent_only: form.agent_only,
            invitees,
            busy: form.busy,
            problem: form.problem,
            failed: form.failed.as_ref().map(problem),
        })
    }

    #[must_use]
    pub fn model(&self, locale: Locale, can_attach: bool) -> MessagesModel {
        self.model_in(locale, can_attach, &|_| true)
    }

    #[must_use]
    pub fn model_in(
        &self,
        locale: Locale,
        can_attach: bool,
        knows: &dyn Fn(&str) -> bool,
    ) -> MessagesModel {
        let names = Names {
            directory: self.directory.as_ref(),
        };
        let selected = |c: &ConversationView| self.open.as_ref().is_some_and(|t| t.id == c.id);
        let section = |class: ConversationClass| -> Vec<ConversationRow> {
            self.conversations
                .iter()
                .filter(|c| c.class == class)
                .map(|c| row(names, c, selected(c)))
                .collect()
        };
        let people = self
            .entries()
            .into_iter()
            .map(|e| DirectoryRow {
                id: member_row(&e.member),
                selected: self.dm_open_with(&e.member),
                name: e.name,
                handle: e.handle,
                kind: e.kind,
            })
            .collect();
        MessagesModel {
            place: systemprompt_ui_views::frame::work::Place::Pane,
            locale,
            load: self.load.clone(),
            unread: u32::try_from(self.unread).unwrap_or(u32::MAX),
            people_load: if self.directory.is_some() {
                PageLoad::Ready
            } else {
                self.people_load.clone()
            },
            me: self.directory.as_ref().map(|d| DirectoryRow {
                id: member_row(&MemberRef::User(d.me.id.clone())),
                name: names.person(d.me.id.as_str()),
                handle: d.me.username.clone(),
                kind: PartyKind::Person,
                selected: false,
            }),
            conversations: self
                .conversations
                .iter()
                .map(|c| row(names, c, selected(c)))
                .collect(),
            groups: section(ConversationClass::Group),
            direct: section(ConversationClass::Direct),
            agents: section(ConversationClass::Agent),
            agent_conversations: section(ConversationClass::AgentOnly),
            people,
            browse: self.browse.as_ref().map(|b| BrowseView {
                load: b.load.clone(),
                groups: b
                    .channels
                    .iter()
                    .map(|c| BrowseRow {
                        id: RowRef(c.id.to_string()),
                        name: format!("#{}", c.name),
                        members: u32::try_from(c.member_count).unwrap_or(0),
                        joined: c.joined,
                    })
                    .collect(),
            }),
            compose: self.compose_view(),
            thread: self.thread(names, (locale, can_attach), knows),
        }
    }
}
