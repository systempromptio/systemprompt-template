//! The Members state as the views draw it.

use systemprompt_ui_views::business::{GroupDraft, MemberKind, MemberRow, MembersModel};
use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::transcript::RowRef;

use super::people::PeopleState;
use super::wire_people::{Person, PersonKind};

fn row(person: &Person, selected: bool) -> MemberRow {
    let name = person.name();
    let handle = if name == person.username {
        String::new()
    } else {
        format!("@{}", person.username)
    };
    MemberRow {
        id: RowRef(person.id.to_string()),
        name,
        handle,
        kind: match person.kind {
            PersonKind::Person => MemberKind::Person,
            PersonKind::Anonymous => MemberKind::Anonymous,
        },
        selected,
    }
}

impl PeopleState {
    #[must_use]
    pub fn model(&self, locale: Locale) -> MembersModel {
        MembersModel {
            locale,
            place: systemprompt_ui_views::frame::work::Place::Pane,
            load: self.load.clone(),
            members: self
                .members
                .iter()
                .map(|p| row(p, self.selected.contains(&p.id)))
                .collect(),
            more: self.next.is_some(),
            opening: self.opening.as_ref().map(|id| RowRef(id.to_string())),
            group: GroupDraft {
                chosen: u32::try_from(self.selected.len()).unwrap_or(u32::MAX),
                busy: self.creating,
                problem: self.problem,
            },
            failed: self.failed.clone(),
        }
    }
}
