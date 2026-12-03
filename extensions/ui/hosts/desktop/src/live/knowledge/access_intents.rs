//! The access panel's intents carried out: a level changed, a grant revoked
//! or added through the people search, inheritance turned on or off, each
//! drawn at once and put back with its failure named when it is refused.

use systemprompt_models::knowledge::exchange::{KnowledgePerson, KnowledgeTarget};
use systemprompt_models::knowledge::{
    KnowledgeAccessPanel, KnowledgeGrant, KnowledgeGrantChange, KnowledgeInheritChange,
    KnowledgeLevel, KnowledgeSubject,
};
use systemprompt_ui_views::components::mention_field::MentionState;
use systemprompt_ui_views::knowledge::access::{GrantLevel, KnowledgeAccessIntent as A};
use systemprompt_ui_views::transcript::RowRef;

use super::super::LiveApp;
use super::access::{AccessDesk, row_of, wire_kind, wire_level};
use super::effect::{KnowledgeCall, KnowledgeProblem};
use super::tree_intents::send;

fn read_access(app: &mut LiveApp) {
    if let Some(target) = app.knowledge.access.target.clone() {
        send(app, KnowledgeCall::Access(target));
    }
}

pub fn toggle_access(app: &mut LiveApp) {
    let desk = &mut app.knowledge.access;
    if desk.open {
        *desk = AccessDesk::default();
        return;
    }
    let Some(document) = app.knowledge.doc.id.clone() else {
        return;
    };
    *desk = AccessDesk {
        open: true,
        target: Some(KnowledgeTarget::Document(document)),
        ..AccessDesk::default()
    };
    read_access(app);
}

fn changes(panel: &KnowledgeAccessPanel) -> Vec<KnowledgeGrantChange> {
    panel
        .own
        .iter()
        .map(|g| KnowledgeGrantChange {
            subject: g.subject.clone(),
            level: g.level,
        })
        .collect()
}

fn subject_of(panel: &KnowledgeAccessPanel, row: &RowRef) -> Option<KnowledgeSubject> {
    panel
        .own
        .iter()
        .map(|g| &g.subject)
        .chain(panel.inherited.iter().map(|g| &g.subject))
        .find(|s| &row_of(s) == row)
        .cloned()
}

// Why: the grant list the instance keeps is replaced whole; the change is
// drawn first and the panel before it kept to put back.
fn regrant(app: &mut LiveApp, row: RowRef, change: impl FnOnce(&mut Vec<KnowledgeGrant>)) {
    let desk = &mut app.knowledge.access;
    let (Some(target), Some(panel)) = (desk.target.clone(), desk.panel.as_mut()) else {
        return;
    };
    desk.before = Some(panel.clone());
    change(&mut panel.own);
    let grants = changes(panel);
    desk.levels_open = None;
    desk.pending.push(row);
    send(app, KnowledgeCall::Grants { target, grants });
}

fn set_level(app: &mut LiveApp, row: RowRef, level: GrantLevel) {
    let Some(panel) = app.knowledge.access.panel.as_ref() else {
        return;
    };
    let Some(subject) = subject_of(panel, &row) else {
        return;
    };
    let (space, document) = (panel.space.clone(), panel.document.clone());
    regrant(app, row, move |own| {
        let level = wire_level(level);
        match own.iter_mut().find(|g| g.subject == subject) {
            Some(grant) => grant.level = level,
            None => own.push(KnowledgeGrant {
                space,
                document,
                subject,
                level,
            }),
        }
    });
}

fn added(desk: &AccessDesk) -> Option<KnowledgeSubject> {
    let text = desk.add.edit.text.trim().trim_start_matches('@').trim();
    if text.is_empty() {
        return None;
    }
    match desk.kind {
        systemprompt_ui_views::knowledge::access::GrantSubjectKind::User => desk
            .people
            .iter()
            .find(|p| text.contains(&p.name) || p.id.as_str() == text)
            .map(|p| KnowledgeSubject::user(&p.id)),
        kind => Some(KnowledgeSubject {
            kind: wire_kind(kind),
            id: text.to_owned(),
        }),
    }
}

fn add(app: &mut LiveApp) {
    let desk = &mut app.knowledge.access;
    let Some(subject) = added(desk) else {
        desk.failure = Some(KnowledgeProblem::Invalid);
        return;
    };
    let Some(panel) = desk.panel.as_ref() else {
        return;
    };
    let (space, document) = (panel.space.clone(), panel.document.clone());
    desk.add = MentionState::default();
    desk.adding = true;
    let row = row_of(&subject);
    regrant(app, row, move |own| {
        own.retain(|g| g.subject != subject);
        own.push(KnowledgeGrant {
            space,
            document,
            subject,
            level: KnowledgeLevel::Read,
        });
    });
}

fn inherit(app: &mut LiveApp, inherit: bool, copy_inherited: bool) {
    let desk = &mut app.knowledge.access;
    desk.asking_inherit_off = false;
    let Some(KnowledgeTarget::Document(document)) = desk.target.clone() else {
        return;
    };
    if let Some(panel) = desk.panel.as_mut() {
        desk.before = Some(panel.clone());
        panel.inherit_access = inherit;
    }
    let change = KnowledgeInheritChange {
        inherit,
        copy_inherited,
    };
    send(app, KnowledgeCall::Inherit { document, change });
}

pub fn access_intent(app: &mut LiveApp, intent: A) {
    let desk = &mut app.knowledge.access;
    match intent {
        A::Retry => read_access(app),
        A::OpenLevels(row) => {
            desk.levels_open = if desk.levels_open.as_ref() == Some(&row) {
                None
            } else {
                Some(row)
            };
        },
        A::SetLevel { row, level } => set_level(app, row, level),
        A::Revoke(row) => regrant(app, row.clone(), move |own| {
            own.retain(|g| row_of(&g.subject) != row);
        }),
        A::OpenKinds => desk.kinds_open = !desk.kinds_open,
        A::ChooseKind(kind) => {
            desk.kind = kind;
            desk.kinds_open = false;
        },
        A::Add => add(app),
        A::InheritOn => inherit(app, true, false),
        A::AskInheritOff => desk.asking_inherit_off = true,
        A::InheritOffCopy => inherit(app, false, true),
        A::InheritOffEmpty => inherit(app, false, false),
        A::CancelInheritOff => desk.asking_inherit_off = false,
        A::Explain(row) => desk.explain = Some(row),
        A::CloseExplain => desk.explain = None,
        A::DismissFailure => desk.failure = None,
    }
}

// Why: the add field's lens; the words typed since the last look are
// looked up among the instance's people as the field changes.
pub fn add_field(app: &mut LiveApp) -> &mut MentionState {
    let desk = &app.knowledge.access;
    let query = desk
        .add
        .edit
        .text
        .trim()
        .trim_start_matches('@')
        .trim()
        .to_owned();
    if !query.is_empty() && query != desk.asked {
        app.knowledge.access.asked.clone_from(&query);
        send(app, KnowledgeCall::People(query));
    }
    &mut app.knowledge.access.add
}

pub(super) fn on_access(
    app: &mut LiveApp,
    target: &KnowledgeTarget,
    changed: bool,
    result: Result<Box<KnowledgeAccessPanel>, KnowledgeProblem>,
) {
    let desk = &mut app.knowledge.access;
    if desk.target.as_ref() != Some(target) {
        return;
    }
    desk.pending.clear();
    desk.adding = false;
    match result {
        Ok(panel) => {
            desk.panel = Some(*panel);
            desk.before = None;
            desk.problem = None;
        },
        Err(problem) if changed => {
            if let Some(before) = desk.before.take() {
                desk.panel = Some(before);
            }
            desk.failure = Some(problem);
        },
        Err(problem) => desk.problem = Some(problem),
    }
}

pub(super) fn on_people(app: &mut LiveApp, result: Result<Vec<KnowledgePerson>, KnowledgeProblem>) {
    if let Ok(found) = result {
        let people = &mut app.knowledge.access.people;
        for person in found {
            if !people.iter().any(|p| p.id == person.id) {
                people.push(person);
            }
        }
    }
}
