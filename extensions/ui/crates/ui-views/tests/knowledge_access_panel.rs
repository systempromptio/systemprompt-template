// The knowledge base's access panel as a manager and as a reader: grants
// with their badge, source and level, the level menu, revoking, the
// inheritance switch and its copy question, adding by kind, and one
// person's explanation.

use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::knowledge::access::{
    AccessExplanation, ExplainStep, ExplainVia, GrantLevel, GrantSubjectKind,
    KnowledgeAccessIntent, KnowledgeGrantTarget, knowledge_access_bindings,
};
use systemprompt_ui_views::transcript::RowRef;

use crate::knowledge_access_support::{host, panel, view};
use crate::work_support::{assert_labelled, click, find, has, run};

#[test]
fn knowledge_access_grants_show_badge_source_and_level() {
    let rt = run(host(panel(Locale::En, GrantLevel::Manage)), view, false);
    assert_labelled(&rt);
    assert_eq!(
        find(&rt, "knowledge-access-lede").text.as_deref(),
        Some("The Brain decides who can open and change this document. You: Can manage.")
    );
    assert_eq!(
        find(&rt, "knowledge-access-badge-group-sales")
            .label
            .as_deref(),
        Some("Inherited")
    );
    assert_eq!(
        find(&rt, "knowledge-access-from-group-sales")
            .text
            .as_deref(),
        Some("From Handbook")
    );
    assert_eq!(
        find(&rt, "knowledge-access-badge-user-u-ana")
            .label
            .as_deref(),
        Some("Explicit")
    );
    assert_eq!(
        find(&rt, "knowledge-access-from-user-u-ana")
            .text
            .as_deref(),
        Some("Set on this document")
    );
    assert_eq!(
        find(&rt, "knowledge-access-level-user-u-ana")
            .label
            .as_deref(),
        Some("Access for Ana")
    );
    assert!(has(&rt, "knowledge-access-add-row"));
}

#[test]
fn knowledge_access_level_menu_sets_and_revokes() {
    let mut rt = run(host(panel(Locale::En, GrantLevel::Manage)), view, false);
    click(&mut rt, "knowledge-access-level-user-u-ana");
    let ana = RowRef("user-u-ana".to_owned());
    rt.update(|h, _| {
        assert_eq!(h.intents, [KnowledgeAccessIntent::OpenLevels(ana.clone())]);
        h.intents.clear();
        h.view.levels_open = Some(ana.clone());
    });
    rt.frame(0.0);
    assert!(
        has(&rt, "knowledge-access-level-user-u-ana-none"),
        "a document offers the none cut"
    );
    click(&mut rt, "knowledge-access-level-user-u-ana-manage");
    rt.update(|h, _| {
        assert_eq!(
            h.intents.first(),
            Some(&KnowledgeAccessIntent::SetLevel {
                row: ana.clone(),
                level: GrantLevel::Manage
            })
        );
        h.intents.clear();
    });
    rt.frame(0.0);
    click(&mut rt, "knowledge-access-revoke-user-u-ana");
    rt.update(|h, _| {
        assert_eq!(
            h.intents.first(),
            Some(&KnowledgeAccessIntent::Revoke(ana.clone()))
        );
    });
}

#[test]
fn knowledge_access_an_inherited_grant_is_overridden_never_revoked() {
    let mut h = host(panel(Locale::En, GrantLevel::Manage));
    h.view.levels_open = Some(RowRef("group-sales".to_owned()));
    let rt = run(h, view, false);
    assert!(has(&rt, "knowledge-access-level-group-sales-write"));
    assert!(!has(&rt, "knowledge-access-revoke-group-sales"));
}

#[test]
fn knowledge_access_a_space_offers_no_none_level() {
    let mut h = host(panel(Locale::En, GrantLevel::Manage));
    h.view.target = KnowledgeGrantTarget::Space;
    h.view.levels_open = Some(RowRef("user-u-ana".to_owned()));
    let rt = run(h, view, false);
    assert!(!has(&rt, "knowledge-access-level-user-u-ana-none"));
    assert!(
        !has(&rt, "knowledge-access-inherit"),
        "a space inherits from nothing"
    );
    assert_eq!(
        find(&rt, "knowledge-access-from-user-u-ana")
            .text
            .as_deref(),
        Some("Set on this space")
    );
}

#[test]
fn knowledge_access_a_reader_without_manage_sees_and_changes_nothing() {
    let mut rt = run(host(panel(Locale::En, GrantLevel::Read)), view, false);
    assert_labelled(&rt);
    assert!(!has(&rt, "knowledge-access-add-row"));
    assert!(has(&rt, "knowledge-access-read-only"));
    assert_eq!(
        find(&rt, "knowledge-access-level-user-u-ana")
            .label
            .as_deref(),
        Some("Can edit")
    );
    click(&mut rt, "knowledge-access-level-user-u-ana");
    click(&mut rt, "knowledge-access-inherit");
    rt.update(|h, _| assert!(h.intents.is_empty(), "{:?}", h.intents));
}

#[test]
fn knowledge_access_a_git_mirror_is_read_only_for_a_manager() {
    let mut h = host(panel(Locale::En, GrantLevel::Manage));
    h.view.mirror = true;
    let rt = run(h, view, false);
    assert!(has(&rt, "knowledge-access-mirror"));
    assert!(!has(&rt, "knowledge-access-add-row"));
    assert_eq!(
        find(&rt, "knowledge-access-lede").text.as_deref(),
        Some("The Brain decides who can open and change this document. You: Can read.")
    );
}

#[test]
fn knowledge_access_turning_inheritance_off_asks_to_copy() {
    let mut rt = run(host(panel(Locale::En, GrantLevel::Manage)), view, false);
    click(&mut rt, "knowledge-access-inherit");
    rt.update(|h, _| {
        assert_eq!(h.intents, [KnowledgeAccessIntent::AskInheritOff]);
        h.intents.clear();
        h.view.asking_inherit_off = true;
    });
    rt.frame(0.0);
    assert!(has(&rt, "knowledge-access-inherit-off-dialog"));
    click(&mut rt, "knowledge-access-inherit-copy");
    rt.update(|h, _| {
        assert_eq!(
            h.intents.first(),
            Some(&KnowledgeAccessIntent::InheritOffCopy)
        );
        h.intents.clear();
    });
    rt.frame(0.0);
    click(&mut rt, "knowledge-access-inherit-empty");
    rt.update(|h, _| {
        assert_eq!(
            h.intents.first(),
            Some(&KnowledgeAccessIntent::InheritOffEmpty)
        );
    });
}

#[test]
fn knowledge_access_inheritance_off_turns_back_on() {
    let mut h = host(panel(Locale::En, GrantLevel::Manage));
    h.view.inherit = false;
    let mut rt = run(h, view, false);
    click(&mut rt, "knowledge-access-inherit");
    rt.update(|h, _| assert_eq!(h.intents, [KnowledgeAccessIntent::InheritOn]));
}

#[test]
fn knowledge_access_adding_chooses_a_kind_and_waits_for_a_name() {
    let mut rt = run(host(panel(Locale::En, GrantLevel::Manage)), view, false);
    click(&mut rt, "knowledge-access-add-send");
    click(&mut rt, "knowledge-access-kind");
    rt.update(|h, _| {
        assert_eq!(
            h.intents,
            [KnowledgeAccessIntent::OpenKinds],
            "nothing named, nothing added"
        );
        h.intents.clear();
        h.view.kinds_open = true;
    });
    rt.frame(0.0);
    click(&mut rt, "knowledge-access-kind-role");
    rt.update(|h, _| {
        assert_eq!(
            h.intents.first(),
            Some(&KnowledgeAccessIntent::ChooseKind(GrantSubjectKind::Role))
        );
        h.view.kind = GrantSubjectKind::Role;
        h.view.kinds_open = false;
    });
    rt.frame(0.0);
    assert_eq!(
        find(&rt, "knowledge-access-add-row").label.as_deref(),
        Some("Share with a role")
    );
}

#[test]
fn knowledge_access_explains_one_persons_access() {
    let mut rt = run(host(panel(Locale::En, GrantLevel::Read)), view, false);
    assert!(
        !has(&rt, "knowledge-access-explain-group-sales"),
        "a group is not a person"
    );
    click(&mut rt, "knowledge-access-explain-user-u-ana");
    rt.update(|h, _| {
        assert_eq!(
            h.intents,
            [KnowledgeAccessIntent::Explain(RowRef(
                "user-u-ana".to_owned()
            ))]
        );
        h.intents.clear();
        h.view.explanation = Some(AccessExplanation {
            row: RowRef("user-u-ana".to_owned()),
            person: "Ana".to_owned(),
            level: Some(GrantLevel::Write),
            steps: vec![
                ExplainStep {
                    via: ExplainVia::Own,
                    level: GrantLevel::Write,
                },
                ExplainStep {
                    via: ExplainVia::Group {
                        name: "Sales".to_owned(),
                    },
                    level: GrantLevel::Read,
                },
            ],
        });
    });
    rt.frame(0.0);
    assert_labelled(&rt);
    assert_eq!(
        find(&rt, "knowledge-access-explain-verdict")
            .text
            .as_deref(),
        Some("Ana: Can edit")
    );
    assert_eq!(
        find(&rt, "knowledge-access-explain-step-1")
            .label
            .as_deref(),
        Some("Through the group Sales: Can read")
    );
    click(&mut rt, "knowledge-access-explain-close");
    rt.update(|h, _| assert_eq!(h.intents, [KnowledgeAccessIntent::CloseExplain]));
}

#[test]
fn knowledge_access_every_intent_has_a_binding_in_every_language() {
    for locale in [Locale::En, Locale::Es, Locale::Fr, Locale::Nl] {
        assert_eq!(knowledge_access_bindings(locale).len(), 20);
    }
}
