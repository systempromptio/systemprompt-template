//! Settings' permission rules: read from the settings files, a rule added
//! to and removed from the user's file through a save that shows Saving and
//! settles Saved or refused with its cause, a rule set elsewhere refused with
//! why, and a write that lands read again for Settings and Governance.

use systemprompt_harness::client::screen::settings::{Entry, FileRules};
use systemprompt_models::session::rules::{Action, Rule};
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::governance::PolicySource;
use systemprompt_ui_views::settings::{RuleRow, SaveState, SettingsIntent};
use systemprompt_ui_views::transcript::RowRef;

use super::super::destinations::governance::{self, GovernanceEffect, GovernanceRead};
use super::super::rules::{HeldRules, ListedRule, RulesEffect, RulesEvent, RulesFailure, row_key};
use super::super::settings::{RULE_KEY, SETTINGS_ID, apply};
use super::super::{Effect, Event, LiveApp, intents};
use super::signed_in;

fn entry(permission: &str, pattern: &str, key: Option<Vec<String>>) -> Entry {
    Entry {
        rule: Rule::new(permission, pattern, Action::Allow),
        key,
        shorthand: false,
    }
}

fn held() -> HeldRules {
    let mine = entry(
        "bash",
        "git *",
        Some(vec!["bash".to_owned(), "git *".to_owned()]),
    );
    let theirs = entry("edit", "*", Some(vec!["edit".to_owned(), "*".to_owned()]));
    let listed = |id: &str, e: &Entry, source, editable| ListedRule {
        row: RuleRow {
            id: RowRef(id.to_owned()),
            rule: e.rule.clone(),
            source,
            editable,
        },
        entry: e.clone(),
    };
    HeldRules {
        user: FileRules {
            entries: vec![mine.clone()],
            editable: true,
        },
        listed: vec![
            listed("user.0", &mine, PolicySource::User, true),
            listed("project0.0", &theirs, PolicySource::Project, false),
        ],
    }
}

fn opened() -> LiveApp {
    let mut app = signed_in();
    intents::frame(
        &mut app,
        FrameIntent::OpenDestination(SETTINGS_ID.to_owned()),
    );
    assert!(
        app.take_effects()
            .iter()
            .any(|e| matches!(e, Effect::Rules(RulesEffect::Read { .. })))
    );
    app.on(Event::Rules(RulesEvent::Read(Ok(held()))));
    app
}

#[test]
fn opening_settings_reads_the_rules_and_lists_them() {
    let app = opened();
    let rows = app.settings.rules.rows();
    assert_eq!(rows.len(), 2);
    assert!(rows[0].editable);
    assert!(!rows[1].editable);
}

#[test]
fn a_rule_is_added_through_a_save_and_the_draft_clears_when_it_lands() {
    let mut app = opened();
    apply(&mut app, SettingsIntent::AddRule);
    assert!(app.settings.draft.tried);
    assert!(app.take_effects().is_empty());
    app.settings.draft.permission = TextEdit::new("webfetch");
    app.settings.draft.pattern = TextEdit::new("*");
    apply(&mut app, SettingsIntent::AddRule);
    assert_eq!(app.settings.saves.get(RULE_KEY), SaveState::Saving);
    let effects = app.take_effects();
    let Some(Effect::Rules(RulesEffect::Write { key, edit })) = effects.first() else {
        panic!("Add sent no write: {effects:?}");
    };
    assert_eq!(key, RULE_KEY);
    assert_eq!(
        edit.key,
        vec![
            "permission".to_owned(),
            "webfetch".to_owned(),
            "*".to_owned()
        ]
    );
    app.on(Event::Rules(RulesEvent::Written {
        key: RULE_KEY.to_owned(),
        result: Ok(()),
    }));
    assert_eq!(app.settings.saves.get(RULE_KEY), SaveState::Saved);
    assert_eq!(app.settings.draft.permission.text, "");
    assert!(!app.settings.draft.tried);
    assert!(
        app.take_effects()
            .iter()
            .any(|e| matches!(e, Effect::Rules(RulesEffect::Read { .. })))
    );
}

#[test]
fn a_rule_of_the_users_file_is_removed_and_a_refused_write_says_why() {
    let mut app = opened();
    let id = RowRef("user.0".to_owned());
    apply(&mut app, SettingsIntent::RemoveRule(id.clone()));
    assert_eq!(app.settings.saves.get(&row_key(&id)), SaveState::Saving);
    let effects = app.take_effects();
    assert!(matches!(
        effects.first(),
        Some(Effect::Rules(RulesEffect::Write { edit, .. })) if edit.value.is_none()
            && edit.key == vec!["permission".to_owned(), "bash".to_owned(), "git *".to_owned()]
    ));
    let failure = RulesFailure::Unwritten("/home/a/settings.json".to_owned());
    app.on(Event::Rules(RulesEvent::Written {
        key: row_key(&id),
        result: Err(failure.clone()),
    }));
    assert_eq!(
        app.settings.saves.get(&row_key(&id)),
        SaveState::Refused {
            cause: failure.to_string()
        }
    );
}

#[test]
fn a_rule_set_elsewhere_is_listed_and_refused_with_why() {
    let mut app = opened();
    let id = RowRef("project0.0".to_owned());
    apply(&mut app, SettingsIntent::RemoveRule(id.clone()));
    assert_eq!(
        app.settings.saves.get(&row_key(&id)),
        SaveState::Refused {
            cause: RulesFailure::Elsewhere.to_string()
        }
    );
    assert!(app.take_effects().is_empty());
}

#[test]
fn a_write_that_lands_reads_governance_again_once_it_was_read() {
    let mut app = opened();
    governance::settle(
        &mut app,
        None,
        Ok(GovernanceRead {
            layers: Vec::new(),
            decisions: Vec::new(),
            at: chrono::Utc::now(),
        }),
    );
    app.on(Event::Rules(RulesEvent::Written {
        key: RULE_KEY.to_owned(),
        result: Ok(()),
    }));
    assert!(
        app.take_effects()
            .iter()
            .any(|e| matches!(e, Effect::Governance(GovernanceEffect::Read { .. })))
    );
}
