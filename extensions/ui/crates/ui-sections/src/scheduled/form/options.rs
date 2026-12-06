//! The routine form's options past the common fields.
//!
//! The folder a local task works in, whether it asks before using a tool, when
//! it notifies, its connectors and the secrets it gets as variables, the
//! cloud's size, repository and ref, the retry policy, the check and the event
//! trigger, and the fields the backend declares. Read from and written to the
//! routine's options by the host.

use systemprompt_ui_components::theme::rune::TextEdit;

use std::collections::BTreeMap;

use super::fields::{BackendField, FieldKind, FieldValue, FieldValues, defaults};
use super::model::FormLocation;
pub use super::option_values::{CloudSize, FolderAsk, Notify, Permission};

/// One MCP connector as the form edits it: with an address the credential
/// is its token (sent in `header` when one is named), without one the
/// credential is the address.
#[derive(Debug, Clone, Default)]
pub struct ConnectorRow {
    pub name: TextEdit,
    pub url: TextEdit,
    pub header: TextEdit,
    pub credential: Option<String>,
}

/// One secret handed to the task as an environment variable.
#[derive(Debug, Clone, Default)]
pub struct VariableRow {
    pub name: TextEdit,
    pub credential: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
// Why: lint-ok: core-duplicate a schedule form's editable connector draft, not a credential ref
pub struct DraftConnector {
    pub name: String,
    pub url: Option<String>,
    pub header: Option<String>,
    pub credential: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DraftRetry {
    pub attempts: u32,
    pub minutes: u32,
}

/// The options as a save hands them out and the host reads them in.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DraftOptions {
    pub folder: Option<String>,
    pub permission: Permission,
    pub notify: Notify,
    pub connectors: Vec<DraftConnector>,
    pub variables: Vec<(String, String)>,
    pub size: CloudSize,
    pub repository: Option<String>,
    pub branch: Option<String>,
    pub retry: Option<DraftRetry>,
    pub check: Option<String>,
    pub event: Option<(String, String)>,
    pub values: FieldValues,
}

/// What the host lends the options.
///
/// Whether it saves them at all (a host that does not answers Withheld for
/// the whole block), whether it opens a folder dialog,
/// whether the cloud offers Large, the most connectors and variables, the
/// secrets a row can pick, whether it runs a check or an event trigger, and
/// the backend's own fields.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct OptionChoices {
    pub served: bool,
    pub folder: bool,
    pub large: bool,
    pub connectors_max: usize,
    pub variables_max: usize,
    pub secrets: Vec<String>,
    pub check: bool,
    pub event: bool,
    pub fields: Vec<BackendField>,
}

/// The options as the person edits them.
#[derive(Debug, Clone)]
pub struct FormOptions {
    pub folder: Option<String>,
    pub folder_ask: FolderAsk,
    pub permission: Permission,
    pub notify: Notify,
    pub connectors: Vec<ConnectorRow>,
    pub variables: Vec<VariableRow>,
    pub size: CloudSize,
    pub repository: TextEdit,
    pub branch: TextEdit,
    pub retry: bool,
    pub attempts: TextEdit,
    pub minutes: TextEdit,
    pub check: TextEdit,
    pub event_server: TextEdit,
    pub event_name: TextEdit,
    pub values: FieldValues,
    pub texts: BTreeMap<String, TextEdit>,
}

fn given(edit: &TextEdit) -> Option<String> {
    let text = edit.text.trim();
    (!text.is_empty()).then(|| text.to_owned())
}

// Why: a row the person added and left blank is not saved.
const fn blank_connector(row: &DraftConnector) -> bool {
    row.name.is_empty() && row.credential.is_empty() && row.url.is_none()
}

impl FormOptions {
    // Why: a new routine's options: asks first, notifies on failures, the
    // standard size, three tries ten minutes apart once retry is on, and
    // the backend's declared defaults.
    #[must_use]
    pub fn new(choices: &OptionChoices) -> Self {
        Self {
            folder: None,
            folder_ask: FolderAsk::Idle,
            permission: Permission::Ask,
            notify: Notify::Failures,
            connectors: Vec::new(),
            variables: Vec::new(),
            size: CloudSize::Standard,
            repository: TextEdit::default(),
            branch: TextEdit::new("main"),
            retry: false,
            attempts: TextEdit::new("3"),
            minutes: TextEdit::new("10"),
            check: TextEdit::default(),
            event_server: TextEdit::default(),
            event_name: TextEdit::default(),
            values: defaults(&choices.fields),
            texts: choices
                .fields
                .iter()
                .filter(|f| f.kind == FieldKind::Text)
                .filter_map(|f| match &f.default {
                    Some(FieldValue::Text(text)) => Some((f.key.clone(), TextEdit::new(text))),
                    _ => None,
                })
                .collect(),
        }
    }

    // Why: a backend text field is typed into its own edit; its text is the
    // field's value, and an emptied one falls back to the default.
    fn values(&self, fields: &[BackendField]) -> FieldValues {
        let mut values = self.values.clone();
        for field in fields.iter().filter(|f| f.kind == FieldKind::Text) {
            if let Some(edit) = self.texts.get(&field.key) {
                let text = edit.text.trim();
                if text.is_empty() {
                    values.remove(&field.key);
                } else {
                    values.insert(field.key.clone(), FieldValue::Text(text.to_owned()));
                }
            }
        }
        values
    }

    // Why: what is saved; the folder only for this computer, the size,
    // repository and ref only for the cloud.
    #[must_use]
    pub fn draft(&self, location: FormLocation, fields: &[BackendField]) -> DraftOptions {
        let cloud = location == FormLocation::Cloud;
        let connectors = self
            .connectors
            .iter()
            .map(|r| DraftConnector {
                name: r.name.text.trim().to_owned(),
                url: given(&r.url),
                header: given(&r.header).filter(|_| !r.url.text.trim().is_empty()),
                credential: r.credential.clone().unwrap_or_default(),
            })
            .filter(|r| !blank_connector(r))
            .collect();
        let variables = self
            .variables
            .iter()
            .map(|r| {
                (
                    r.name.text.trim().to_owned(),
                    r.credential.clone().unwrap_or_default(),
                )
            })
            .filter(|(n, c)| !n.is_empty() || !c.is_empty())
            .collect();
        let event = match (given(&self.event_server), given(&self.event_name)) {
            (None, None) => None,
            (server, name) => Some((server.unwrap_or_default(), name.unwrap_or_default())),
        };
        DraftOptions {
            folder: self.folder.clone().filter(|_| !cloud),
            permission: self.permission,
            notify: self.notify,
            connectors,
            variables,
            size: if cloud {
                self.size
            } else {
                CloudSize::Standard
            },
            repository: given(&self.repository).filter(|_| cloud),
            branch: given(&self.branch)
                .filter(|_| cloud && !self.repository.text.trim().is_empty()),
            retry: self.retry.then(|| DraftRetry {
                attempts: self.attempts.text.trim().parse().unwrap_or(0),
                minutes: self.minutes.text.trim().parse().unwrap_or(0),
            }),
            check: given(&self.check),
            event,
            values: self.values(fields),
        }
    }

    pub fn read(&mut self, draft: &DraftOptions, fields: &[BackendField]) {
        self.folder.clone_from(&draft.folder);
        self.permission = draft.permission;
        self.notify = draft.notify;
        self.connectors = draft
            .connectors
            .iter()
            .map(|c| ConnectorRow {
                name: TextEdit::new(&c.name),
                url: TextEdit::new(c.url.as_deref().unwrap_or_default()),
                header: TextEdit::new(c.header.as_deref().unwrap_or_default()),
                credential: (!c.credential.is_empty()).then(|| c.credential.clone()),
            })
            .collect();
        self.variables = draft
            .variables
            .iter()
            .map(|(n, c)| VariableRow {
                name: TextEdit::new(n),
                credential: (!c.is_empty()).then(|| c.clone()),
            })
            .collect();
        self.size = draft.size;
        self.repository = TextEdit::new(draft.repository.as_deref().unwrap_or_default());
        if let Some(branch) = &draft.branch {
            self.branch = TextEdit::new(branch);
        }
        self.retry = draft.retry.is_some();
        if let Some(retry) = draft.retry {
            self.attempts = TextEdit::new(retry.attempts.to_string());
            self.minutes = TextEdit::new(retry.minutes.to_string());
        }
        self.check = TextEdit::new(draft.check.as_deref().unwrap_or_default());
        let (server, name) = draft.event.clone().unwrap_or_default();
        self.event_server = TextEdit::new(server);
        self.event_name = TextEdit::new(name);
        for (key, value) in &draft.values {
            self.values.insert(key.clone(), value.clone());
            let typed = fields
                .iter()
                .any(|f| &f.key == key && f.kind == FieldKind::Text);
            if let (true, FieldValue::Text(text)) = (typed, value) {
                self.texts.insert(key.clone(), TextEdit::new(text));
            }
        }
    }
}
