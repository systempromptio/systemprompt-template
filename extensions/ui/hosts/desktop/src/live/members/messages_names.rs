//! Who a member is as this window names them: a person by display name, then
//! username, then id; an agent by display name, then name.
//!
//! A row of the people list, an invitee or a direct-message press names its
//! member as `user:<id>` or `agent:<name>`.

use systemprompt_identifiers::UserId;
use systemprompt_messaging_wire::{
    ConversationKind, ConversationView, Directory, Member, MemberKind, MemberRef,
};
use systemprompt_ui_views::business::PartyKind;
use systemprompt_ui_views::transcript::RowRef;

const USER: &str = "user:";
const AGENT: &str = "agent:";

#[must_use]
pub fn member_row(member: &MemberRef) -> RowRef {
    RowRef(match member {
        MemberRef::User(id) => format!("{USER}{id}"),
        MemberRef::Agent(name) => format!("{AGENT}{name}"),
    })
}

#[must_use]
pub fn member_of(row: &RowRef) -> Option<MemberRef> {
    if let Some(id) = row.0.strip_prefix(USER).filter(|id| !id.is_empty()) {
        return Some(MemberRef::User(UserId::new(id)));
    }
    row.0
        .strip_prefix(AGENT)
        .filter(|name| !name.is_empty())
        .map(|name| MemberRef::Agent(name.to_owned()))
}

#[must_use]
pub fn same_member(member: &Member, wanted: &MemberRef) -> bool {
    match wanted {
        MemberRef::User(id) => member.kind == MemberKind::User && member.id.as_str() == id.as_str(),
        MemberRef::Agent(name) => member.kind == MemberKind::Agent && member.id.as_str() == name,
    }
}

#[derive(Debug, Clone)]
pub struct DirectoryEntry {
    pub member: MemberRef,
    pub name: String,
    pub handle: String,
    pub kind: PartyKind,
}

#[must_use]
pub fn directory_people(directory: &Directory) -> Vec<DirectoryEntry> {
    let people = directory
        .people
        .iter()
        .filter(|p| p.id != directory.me.id)
        .map(|p| DirectoryEntry {
            member: MemberRef::User(p.id.clone()),
            name: p
                .display_name
                .clone()
                .filter(|n| !n.trim().is_empty())
                .unwrap_or_else(|| p.username.clone()),
            handle: p.username.clone(),
            kind: PartyKind::Person,
        });
    let agents = directory.agents.iter().map(|a| DirectoryEntry {
        member: MemberRef::Agent(a.name.clone()),
        name: if a.display_name.trim().is_empty() {
            a.name.clone()
        } else {
            a.display_name.clone()
        },
        handle: a.name.clone(),
        kind: PartyKind::Agent,
    });
    people.chain(agents).collect()
}

#[derive(Debug, Clone, Copy)]
pub struct Names<'a> {
    pub directory: Option<&'a Directory>,
}

impl Names<'_> {
    #[must_use]
    pub fn me(&self) -> Option<&str> {
        self.directory.map(|d| d.me.id.as_str())
    }

    #[must_use]
    pub fn person(&self, id: &str) -> String {
        self.directory
            .and_then(|d| {
                std::iter::once(&d.me)
                    .chain(d.people.iter())
                    .find(|p| p.id.as_str() == id)
            })
            .map_or_else(
                || id.to_owned(),
                |p| {
                    p.display_name
                        .clone()
                        .filter(|n| !n.trim().is_empty())
                        .unwrap_or_else(|| p.username.clone())
                },
            )
    }

    #[must_use]
    pub fn agent(&self, name: &str) -> String {
        self.directory
            .and_then(|d| d.agents.iter().find(|a| a.name == name))
            .filter(|a| !a.display_name.trim().is_empty())
            .map_or_else(|| name.to_owned(), |a| a.display_name.clone())
    }

    #[must_use]
    pub fn member(&self, member: &Member) -> String {
        match member.kind {
            MemberKind::User => self.person(member.id.as_str()),
            MemberKind::Agent => self.agent(member.id.as_str()),
        }
    }

    #[must_use]
    pub fn others<'c>(&self, c: &'c ConversationView) -> Vec<&'c Member> {
        let me = self.me();
        let others: Vec<&Member> = c
            .members
            .iter()
            .filter(|m| !(m.kind == MemberKind::User && Some(m.id.as_str()) == me))
            .collect();
        if others.is_empty() {
            c.members.iter().collect()
        } else {
            others
        }
    }

    #[must_use]
    pub fn title(&self, c: &ConversationView) -> String {
        if let Some(name) = c.name.as_deref().filter(|n| !n.is_empty()) {
            return format!("#{name}");
        }
        let names: Vec<String> = self.others(c).into_iter().map(|m| self.member(m)).collect();
        if names.is_empty() {
            c.id.to_string()
        } else {
            names.join(", ")
        }
    }

    #[must_use]
    pub fn avatar(&self, c: &ConversationView) -> String {
        if c.kind == ConversationKind::Dm
            && let Some(other) = self.others(c).first()
        {
            return other.id.to_string();
        }
        c.id.to_string()
    }

    #[must_use]
    pub fn roster(&self, c: &ConversationView) -> String {
        c.members
            .iter()
            .map(|m| self.member(m))
            .collect::<Vec<_>>()
            .join(", ")
    }
}
