//! What a credential must be before it is sent.
//!
//! What a credential must be before it is sent, said on the field that has
//! it, with the same rules the cloud farm checks: a name of letters,
//! digits, dots, dashes and underscores up to 63, and a value by its kind.

use super::model::{CredentialKind, HeldCredential};

/// The add form's fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
// Why: lint-ok: core-duplicate the credential add form's fields; core's rules are app/routines
pub enum CredentialField {
    Name,
    Value,
}

/// What keeps a credential from being saved.
#[derive(Debug, Clone, PartialEq, Eq)]
// Why: lint-ok: core-duplicate the add form's validation problems; core's rules are app/routines
pub enum CredentialProblem {
    NameEmpty,
    NameLong,
    NameStart,
    NameChars,
    ValueEmpty,
    ValueLong,
    ValueSpaces,
    ValueUrl,
    ValueShort,
    ExistsOther { name: String, kind: CredentialKind },
}

// Why: the most a value may be, in characters: a token, not a file.
const LONGEST: usize = 4_096;
// Why: the fewest characters another secret may have.
const SHORTEST: usize = 6;
const NAME_MOST: usize = 63;

const fn name_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-')
}

fn name_problem(name: &str) -> Option<CredentialProblem> {
    let first = name.chars().next()?;
    if name.chars().count() > NAME_MOST {
        return Some(CredentialProblem::NameLong);
    }
    if !first.is_ascii_alphanumeric() {
        return Some(CredentialProblem::NameStart);
    }
    (!name.chars().all(name_char)).then_some(CredentialProblem::NameChars)
}

fn value_problem(kind: CredentialKind, value: &str) -> Option<CredentialProblem> {
    if value.is_empty() {
        return Some(CredentialProblem::ValueEmpty);
    }
    if value.chars().count() > LONGEST {
        return Some(CredentialProblem::ValueLong);
    }
    let spaced = value.chars().any(char::is_whitespace);
    match kind {
        CredentialKind::McpToken if spaced => Some(CredentialProblem::ValueSpaces),
        CredentialKind::McpUrl
            if spaced || !value.starts_with("https://") || value.len() <= "https://".len() =>
        {
            Some(CredentialProblem::ValueUrl)
        },
        CredentialKind::Generic if value.chars().count() < SHORTEST => {
            Some(CredentialProblem::ValueShort)
        },
        _ => None,
    }
}

// Why: every problem with what is typed, the name's first.
#[must_use]
pub fn credential_problems(
    kind: CredentialKind,
    name: &str,
    value: &str,
) -> Vec<(CredentialField, CredentialProblem)> {
    let mut found = Vec::new();
    if name.is_empty() {
        found.push((CredentialField::Name, CredentialProblem::NameEmpty));
    } else if let Some(p) = name_problem(name) {
        found.push((CredentialField::Name, p));
    }
    if let Some(p) = value_problem(kind, value) {
        found.push((CredentialField::Value, p));
    }
    found
}

/// What saving under a name does to the credentials already held.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Existing {
    New,
    Replace(HeldCredential),
    Other(HeldCredential),
}

// Why: a name held as the same kind is replaced once the person says so;
// held as another kind it is refused, since routines using it would break.
#[must_use]
pub fn existing(items: &[HeldCredential], name: &str, kind: CredentialKind) -> Existing {
    match items.iter().find(|c| !c.managed && c.name == name) {
        None => Existing::New,
        Some(c) if c.kind == kind => Existing::Replace(c.clone()),
        Some(c) => Existing::Other(c.clone()),
    }
}
