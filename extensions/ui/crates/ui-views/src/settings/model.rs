//! What the settings page reads. Core publishes the theme choice
//! (`preferences::ThemeChoice`), the rule shape (`Rule`, `Action`) and
//! the instance and its sync; the permission settings model that reads
//! rule files is behind core's device composition, which this workspace
//! does not link, and there is no model for the model list or the build's
//! provenance, so the host reduces those to the rows below.

use systemprompt_screens::config::{Action, Rule};
use systemprompt_ui_components::theme::Embedded;
use systemprompt_ui_components::theme::rune::TextEdit;

use super::{SettingsCatalog, SettingsSection, ThemeChoice};
use crate::governance::{LiveLine, PageLoad, PolicySource};
use crate::transcript::RowRef;

/// Where one control's last change stands. A refusal keeps its cause; the
/// control shows the value the host rolled back to.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum SaveState {
    #[default]
    Saved,
    Saving,
    Refused {
        cause: String,
    },
}

/// The save state of each control by its key; a control not listed is
/// saved.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SaveBook(pub Vec<(String, SaveState)>);

impl SaveBook {
    #[must_use]
    pub fn get(&self, key: &str) -> SaveState {
        self.0
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, state)| state.clone())
            .unwrap_or_default()
    }

    pub fn set(&mut self, key: impl Into<String>, state: SaveState) {
        let key = key.into();
        self.0.retain(|(k, _)| *k != key);
        if state != SaveState::Saved {
            self.0.push((key, state));
        }
    }
}

/// The signed-in account and its instance.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountFacts {
    pub line: LiveLine,
    pub host: String,
    pub user: Option<String>,
    pub organisation: Option<String>,
}

/// A model the instance offers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelChoice {
    pub id: RowRef,
    pub name: String,
    pub provider: String,
}

/// A permission rule as the list shows it; `editable` when it sits in a
/// file this app writes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleRow {
    pub id: RowRef,
    pub rule: Rule,
    pub source: PolicySource,
    pub editable: bool,
}

/// The rule being written in the editor; `tried` once Add was pressed, so
/// errors show only after the person has asked for the rule.
#[derive(Debug, Clone, PartialEq)]
pub struct RuleDraft {
    pub permission: TextEdit,
    pub pattern: TextEdit,
    pub action: Action,
    pub tried: bool,
}

impl Default for RuleDraft {
    fn default() -> Self {
        Self {
            permission: TextEdit::default(),
            pattern: TextEdit::default(),
            action: Action::Ask,
            tried: false,
        }
    }
}

/// The build this app is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AboutFacts {
    pub version: String,
    pub build: String,
    pub core: String,
}

/// What the host offers: the sections it lists, in the view's order, and
/// whether the brand can be chosen (not when the brand is fixed per
/// process). The default offers every section and the brand chooser.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SettingsOffers<'a> {
    pub sections: &'a [SettingsSection],
    pub brand: bool,
}

impl Default for SettingsOffers<'_> {
    fn default() -> Self {
        Self {
            sections: &SettingsSection::ALL,
            brand: true,
        }
    }
}

/// Everything the settings page draws from.
#[derive(Debug)]
pub struct SettingsModel<'a> {
    pub offers: SettingsOffers<'a>,
    pub section: Option<SettingsSection>,
    pub load: PageLoad,
    pub account: &'a AccountFacts,
    pub models: &'a [ModelChoice],
    pub default_model: Option<RowRef>,
    pub rules: &'a [RuleRow],
    pub catalog: &'a SettingsCatalog,
    pub draft: &'a RuleDraft,
    pub theme: ThemeChoice,
    pub brand: Embedded,
    pub about: &'a AboutFacts,
    pub search: &'a TextEdit,
    pub saves: &'a SaveBook,
    pub reduced_motion: bool,
}
