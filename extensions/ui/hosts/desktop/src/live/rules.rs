//! Settings' permission rules, read from the files the Governance page reads
//! (the user's settings file, then the project's) and written through the
//! user's settings file only:
//!
//! Add puts a rule there and Remove takes one of its rules out, each a save
//! with its in-flight and refused states. A rule set anywhere else is listed
//! and says why it cannot be removed here. A write that lands reads the rules
//! again for Settings and for Governance.

use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use systemprompt_engine::config::{Layout, Paths, update_global_setting};
use systemprompt_harness::client::screen::settings::{
    Entry, FileRules, RuleEdit, add_edit, parse_file, remove_edit, to_json,
};
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::governance::PolicySource;
use systemprompt_ui_views::settings::{RuleRow, SaveState, validate};
use systemprompt_ui_views::transcript::RowRef;

use super::destinations::governance::GovernanceEffect;
use super::settings::RULE_KEY;
use super::{Effect, Event, LiveApp};

/// What Settings asks of the rule files: a read, or one edit to the user's
/// settings file under the control key whose save it is.
#[derive(Debug, Clone)]
pub enum RulesEffect {
    Read { project: Option<PathBuf> },
    Write { key: String, edit: RuleEdit },
}

/// Why the rules could not be read or written, naming the file.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum RulesFailure {
    #[error("the settings file {0} could not be read")]
    Unreadable(String),
    #[error("the settings file {0} does not hold valid permission rules")]
    Invalid(String),
    #[error("the settings file {0} could not be written")]
    Unwritten(String),
    #[error("the rules have not been read yet; open the section again")]
    Unread,
    #[error("your settings file writes its rules as a list, so change them in the file itself")]
    ListFile,
    #[error("this rule is not set in your settings file, so it cannot be removed here")]
    Elsewhere,
}

/// One listed rule: the row the view draws and where it sits in its file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListedRule {
    pub row: RuleRow,
    pub entry: Entry,
}

/// One read: the user's file as written, and every rule in the order the
/// layers apply.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct HeldRules {
    pub user: FileRules,
    pub listed: Vec<ListedRule>,
}

#[derive(Debug, Clone)]
pub enum RulesEvent {
    Read(Result<HeldRules, RulesFailure>),
    Written {
        key: String,
        result: Result<(), RulesFailure>,
    },
}

/// The rules as Settings holds them: the last read and why the latest failed.
#[derive(Debug, Clone, Default)]
pub struct RulesState {
    pub held: Option<HeldRules>,
    pub failed: Option<RulesFailure>,
}

impl RulesState {
    #[must_use]
    pub fn rows(&self) -> Vec<RuleRow> {
        self.held
            .as_ref()
            .map(|held| held.listed.iter().map(|l| l.row.clone()).collect())
            .unwrap_or_default()
    }
}

#[must_use]
pub fn row_key(id: &RowRef) -> String {
    format!("rule-{}", id.as_str())
}

impl LiveApp {
    pub(super) fn read_rules(&mut self) {
        self.settings.rules.failed = None;
        let project = self.project.clone();
        self.push(Effect::Rules(RulesEffect::Read { project }));
    }

    fn write_rule(&mut self, key: String, edit: RuleEdit) {
        self.settings.saves.set(key.clone(), SaveState::Saving);
        self.push(Effect::Rules(RulesEffect::Write { key, edit }));
    }

    fn refuse_rule(&mut self, key: String, failure: &RulesFailure) {
        let cause = failure.to_string();
        self.settings.saves.set(key, SaveState::Refused { cause });
    }

    pub(super) fn add_rule(&mut self) {
        self.settings.draft.tried = true;
        let rows = self.settings.rules.rows();
        if !validate(&self.settings.draft, &rows).is_empty() {
            return;
        }
        let Some(held) = &self.settings.rules.held else {
            self.refuse_rule(RULE_KEY.to_owned(), &RulesFailure::Unread);
            return;
        };
        let draft = &self.settings.draft;
        match add_edit(
            &held.user,
            &draft.permission.text,
            &draft.pattern.text,
            draft.action,
        ) {
            Some(edit) => self.write_rule(RULE_KEY.to_owned(), edit),
            None => self.refuse_rule(RULE_KEY.to_owned(), &RulesFailure::ListFile),
        }
    }

    pub(super) fn remove_rule(&mut self, id: &RowRef) {
        let key = row_key(id);
        let listed = self
            .settings
            .rules
            .held
            .as_ref()
            .and_then(|held| held.listed.iter().find(|l| &l.row.id == id))
            .cloned();
        let Some(listed) = listed else {
            self.refuse_rule(key, &RulesFailure::Unread);
            return;
        };
        match remove_edit(&listed.entry).filter(|_| listed.row.editable) {
            Some(edit) => self.write_rule(key, edit),
            None => self.refuse_rule(key, &RulesFailure::Elsewhere),
        }
    }

    pub(super) fn on_rules(&mut self, event: RulesEvent) {
        match event {
            RulesEvent::Read(Ok(held)) => {
                self.settings.rules.held = Some(held);
                self.settings.rules.failed = None;
            },
            RulesEvent::Read(Err(failure)) => self.settings.rules.failed = Some(failure),
            RulesEvent::Written {
                key,
                result: Ok(()),
            } => {
                self.settings.saves.set(key.clone(), SaveState::Saved);
                if key == RULE_KEY {
                    self.settings.draft.permission = TextEdit::default();
                    self.settings.draft.pattern = TextEdit::default();
                    self.settings.draft.tried = false;
                }
                self.read_rules();
                self.reread_governance();
            },
            RulesEvent::Written {
                key,
                result: Err(failure),
            } => self.refuse_rule(key, &failure),
        }
    }

    // Why: the Governance page draws the same files; a rule that changed is
    // read again for it once it has been opened.
    fn reread_governance(&mut self) {
        if self.governance.read.is_none() && self.governance.failed.is_none() {
            return;
        }
        let session = self.current().cloned();
        self.governance.begin(session.clone());
        let project = self.project.clone();
        self.push(Effect::Governance(GovernanceEffect::Read {
            session,
            project,
        }));
    }
}

fn read_text(path: &Path) -> Result<Option<String>, RulesFailure> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => {
            tracing::warn!(%error, path = %path.display(), "a settings file could not be read");
            Err(RulesFailure::Unreadable(path.display().to_string()))
        },
    }
}

fn file(path: &Path, home: &Path) -> Result<FileRules, RulesFailure> {
    let Some(text) = read_text(path)? else {
        return Ok(FileRules {
            entries: Vec::new(),
            editable: true,
        });
    };
    parse_file(&text, home).map_err(|error| {
        tracing::warn!(%error, path = %path.display(), "a settings file holds no valid rules");
        RulesFailure::Invalid(path.display().to_string())
    })
}

fn listed(layer: &str, source: PolicySource, rules: &FileRules, writable: bool) -> Vec<ListedRule> {
    rules
        .entries
        .iter()
        .enumerate()
        .map(|(index, entry)| ListedRule {
            row: RuleRow {
                id: RowRef(format!("{layer}.{index}")),
                rule: entry.rule.clone(),
                source,
                editable: writable && rules.editable && entry.key.is_some(),
            },
            entry: entry.clone(),
        })
        .collect()
}

fn read(layout: &Layout, paths: &Paths, project: Option<&Path>) -> Result<HeldRules, RulesFailure> {
    let user = file(&layout.global_settings(paths), &paths.home)?;
    let mut held = listed("user", PolicySource::User, &user, true);
    if let Some(dir) = project {
        for (n, path) in layout.project_settings(dir).iter().enumerate() {
            let rules = file(path, &paths.home)?;
            held.extend(listed(
                &format!("project{n}"),
                PolicySource::Project,
                &rules,
                false,
            ));
        }
    }
    Ok(HeldRules { user, listed: held })
}

fn write(layout: &Layout, paths: &Paths, edit: &RuleEdit) -> Result<(), RulesFailure> {
    let key: Vec<&str> = edit.key.iter().map(String::as_str).collect();
    let value = edit.value.as_ref().map(to_json);
    update_global_setting(paths, layout, &key, value.as_ref())
        .map(drop)
        .map_err(|error| {
            let path = layout.global_settings(paths);
            tracing::warn!(%error, path = %path.display(), "a permission rule was not written");
            RulesFailure::Unwritten(path.display().to_string())
        })
}

// Why: the settings files are small and read and written where they lie.
pub fn run(layout: &Layout, paths: &Paths, effect: RulesEffect) -> Event {
    match effect {
        RulesEffect::Read { project } => {
            Event::Rules(RulesEvent::Read(read(layout, paths, project.as_deref())))
        },
        RulesEffect::Write { key, edit } => {
            let result = write(layout, paths, &edit);
            Event::Rules(RulesEvent::Written { key, result })
        },
    }
}
