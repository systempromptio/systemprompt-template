//! How the options move with what the person asks.
//!
//! A folder asked of the host and its answer, the segmented choices, connector
//! and variable rows and the secret each picks, retry on or off, and a backend
//! field set.

use super::fields::{FieldValue, value_of};
use super::model::RoutineForm;
use super::options::{CloudSize, ConnectorRow, FolderAsk, Notify, Permission, VariableRow};

/// A change the person asks of the routine's options.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OptionIntent {
    ChooseFolder,
    FolderChosen(Option<String>),
    SetPermission(Permission),
    SetNotify(Notify),
    SetSize(CloudSize),
    AddConnector,
    RemoveConnector(usize),
    ConnectorSecret(usize, Option<String>),
    AddVariable,
    RemoveVariable(usize),
    VariableSecret(usize, Option<String>),
    ToggleRetry,
    SetField(String, FieldValue),
    ToggleField(String),
}

const fn room(len: usize, max: usize) -> bool {
    max == 0 || len < max
}

impl RoutineForm {
    // Why: Large is not taken while the cloud does not offer it, and a
    // folder is asked only of a host that can open the dialog; each control
    // says why rather than hiding.
    pub fn update_option(&mut self, intent: OptionIntent) {
        let lent = &self.choices.options;
        let options = &mut self.options;
        match intent {
            OptionIntent::ChooseFolder if lent.folder && options.folder_ask == FolderAsk::Idle => {
                options.folder_ask = FolderAsk::Wanted;
            },
            OptionIntent::FolderChosen(path) => {
                options.folder_ask = FolderAsk::Idle;
                if path.is_some() {
                    options.folder = path;
                }
            },
            OptionIntent::SetPermission(p) => options.permission = p,
            OptionIntent::SetNotify(n) => options.notify = n,
            OptionIntent::SetSize(CloudSize::Large) if !lent.large => {},
            OptionIntent::SetSize(size) => options.size = size,
            OptionIntent::AddConnector if room(options.connectors.len(), lent.connectors_max) => {
                options.connectors.push(ConnectorRow::default());
            },
            OptionIntent::RemoveConnector(i) if i < options.connectors.len() => {
                options.connectors.remove(i);
            },
            OptionIntent::ConnectorSecret(i, secret) => {
                if let Some(row) = options.connectors.get_mut(i) {
                    row.credential = secret;
                }
            },
            OptionIntent::AddVariable if room(options.variables.len(), lent.variables_max) => {
                options.variables.push(VariableRow::default());
            },
            OptionIntent::RemoveVariable(i) if i < options.variables.len() => {
                options.variables.remove(i);
            },
            OptionIntent::VariableSecret(i, secret) => {
                if let Some(row) = options.variables.get_mut(i) {
                    row.credential = secret;
                }
            },
            OptionIntent::ToggleRetry => options.retry = !options.retry,
            OptionIntent::SetField(key, value) => {
                options.values.insert(key, value);
            },
            OptionIntent::ToggleField(key) => {
                let on = lent
                    .fields
                    .iter()
                    .find(|f| f.key == key)
                    .and_then(|f| value_of(f, &options.values))
                    .is_some_and(|v| *v == FieldValue::On(true));
                options.values.insert(key, FieldValue::On(!on));
            },
            _ => {},
        }
    }

    // Why: the warning line a "Do not ask" save carries.
    #[must_use]
    pub fn unattended(&self) -> bool {
        self.options.permission == Permission::Bypass
    }
}
