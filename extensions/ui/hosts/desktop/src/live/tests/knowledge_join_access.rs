//! Brain's access panel and its refused and offline states over the fake
//! knowledge client: a grant added through the people search and revoked, a
//! level change refused and put back, the explanation of one person's access,
//! a denied read, and a dropped connection that keeps the page with its notice.

use systemprompt_identifiers::UserId;
use systemprompt_models::knowledge::exchange::KnowledgePerson;
use systemprompt_ui_views::knowledge::KnowledgeRead;
use systemprompt_ui_views::knowledge::access::{
    AccessPhase, GrantLevel, GrantSource, GrantSubjectKind, KnowledgeAccessIntent,
};
use systemprompt_ui_views::knowledge::document::{KnowledgeDocumentIntent, KnowledgeLoad};
use systemprompt_ui_views::knowledge::modes::EditBlocked;
use systemprompt_ui_views::knowledge::tree::DocTreeIntent;

use super::super::Event;
use super::super::knowledge::{
    KnowledgeEvent, KnowledgeProblem, access_intent, access_view, add_field, doc_tree,
    document_intent, document_page, toggle_access, tree_intent,
};
use super::knowledge_join::{Rig, row};

fn with_access() -> Rig {
    let mut rig = Rig::reading();
    toggle_access(&mut rig.app);
    rig.pump();
    rig
}

#[test]
fn a_person_found_by_name_is_granted_then_revoked() {
    let mut rig = with_access();
    let view = access_view(&rig.app.knowledge, rig.app.locale);
    assert_eq!(view.phase, AccessPhase::Ready);
    assert!(view.can_manage());
    rig.fake.add_person(KnowledgePerson {
        id: UserId::new("user-ana"),
        name: "Ana Ruiz".to_owned(),
        email: None,
    });
    rig.app.knowledge.access.add.edit.text = "@Ana".to_owned();
    let _ = add_field(&mut rig.app);
    rig.pump();
    assert_eq!(rig.app.knowledge.access.found().len(), 1);
    rig.app.knowledge.access.add.edit.text = "@Ana Ruiz".to_owned();
    access_intent(&mut rig.app, KnowledgeAccessIntent::Add);
    let drawn = access_view(&rig.app.knowledge, rig.app.locale);
    assert!(drawn.adding);
    assert!(drawn.grants.iter().any(|g| g.subject.name == "Ana Ruiz"));
    rig.pump();
    let view = access_view(&rig.app.knowledge, rig.app.locale);
    let line = view
        .grants
        .iter()
        .find(|g| g.subject.id == "user-ana")
        .unwrap_or_else(|| panic!("granted: {:?}", view.grants));
    assert_eq!(
        (line.level, &line.source),
        (GrantLevel::Read, &GrantSource::Own)
    );
    access_intent(
        &mut rig.app,
        KnowledgeAccessIntent::Revoke(line.subject.row()),
    );
    rig.pump();
    let view = access_view(&rig.app.knowledge, rig.app.locale);
    assert!(view.grants.iter().all(|g| g.subject.id != "user-ana"));
}

#[test]
fn a_level_change_refused_is_put_back_and_named() {
    let mut rig = with_access();
    access_intent(
        &mut rig.app,
        KnowledgeAccessIntent::ChooseKind(GrantSubjectKind::Role),
    );
    rig.app.knowledge.access.add.edit.text = "editors".to_owned();
    access_intent(&mut rig.app, KnowledgeAccessIntent::Add);
    rig.pump();
    let view = access_view(&rig.app.knowledge, rig.app.locale);
    let editors = view.grants[0].subject.row();
    access_intent(
        &mut rig.app,
        KnowledgeAccessIntent::SetLevel {
            row: editors.clone(),
            level: GrantLevel::Manage,
        },
    );
    assert_eq!(
        access_view(&rig.app.knowledge, rig.app.locale).grants[0].level,
        GrantLevel::Manage
    );
    rig.fake.refuse_next(403, "knowledge_forbidden");
    rig.pump();
    let view = access_view(&rig.app.knowledge, rig.app.locale);
    assert_eq!(view.grants[0].level, GrantLevel::Read);
    assert!(view.failure.is_some());
    access_intent(&mut rig.app, KnowledgeAccessIntent::Explain(editors));
    let view = access_view(&rig.app.knowledge, rig.app.locale);
    let why = view.explanation.unwrap_or_else(|| panic!("explained"));
    assert_eq!(why.level, Some(GrantLevel::Read));
    assert_eq!(why.steps.len(), 1);
}

#[test]
fn turning_inheritance_off_asks_and_then_cuts_it() {
    let mut rig = with_access();
    access_intent(&mut rig.app, KnowledgeAccessIntent::AskInheritOff);
    assert!(access_view(&rig.app.knowledge, rig.app.locale).asking_inherit_off);
    access_intent(&mut rig.app, KnowledgeAccessIntent::InheritOffEmpty);
    rig.pump();
    let view = access_view(&rig.app.knowledge, rig.app.locale);
    assert!(!view.inherit);
    assert!(!view.asking_inherit_off);
}

#[test]
fn a_denied_read_shows_its_state() {
    let mut rig = Rig::opened();
    let backups = rig.backups.clone();
    rig.fake.refuse_next(403, "knowledge_forbidden");
    tree_intent(&mut rig.app, DocTreeIntent::Open(row(&backups)));
    rig.pump();
    let page = document_page(&rig.app.knowledge, rig.app.locale);
    assert!(
        matches!(page.load, KnowledgeLoad::Refused { .. }),
        "{:?}",
        page.load
    );
    document_intent(&mut rig.app, KnowledgeDocumentIntent::Retry);
    rig.pump();
    assert_eq!(
        document_page(&rig.app.knowledge, rig.app.locale).load,
        KnowledgeLoad::Ready
    );
}

#[test]
fn a_dropped_connection_keeps_the_page_with_its_notice() {
    let mut rig = Rig::reading();
    let document = rig.backups.clone();
    rig.app.on(Event::Knowledge(KnowledgeEvent::Tree(Err(
        KnowledgeProblem::Offline,
    ))));
    rig.app.on(Event::Knowledge(KnowledgeEvent::Read {
        document,
        result: Err(KnowledgeProblem::Offline),
    }));
    let tree = doc_tree(&rig.app.knowledge, rig.app.locale);
    assert_eq!(tree.read, KnowledgeRead::Offline { saved: None });
    assert_eq!(tree.spaces.len(), 1);
    let page = document_page(&rig.app.knowledge, rig.app.locale);
    assert_eq!(page.load, KnowledgeLoad::Offline);
    assert_eq!(page.title, "Backups");
    assert_eq!(page.modes.blocked, Some(EditBlocked::Offline));
}
