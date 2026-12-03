//! The credentials pane for the secrets routines use.
//!
//! The credentials a person holds for routines, listed by name and kind and
//! never by value; adding one (its kind, its name, the secret in a masked field
//! that is cleared as it is sent), replacing a value only once asked, granting
//! one to a routine, revoking it, and the expired and missing states with Save
//! again. The host maps core's credential types onto [`HeldCredential`];
//! nothing here reads core.

mod add;
mod bindings;
mod dialogs;
mod draw;
mod words;

use systemprompt_ui_sections::scheduled::credentials::{intent, model, rules};

pub use bindings::credentials_bindings_in;
pub use draw::{CREDENTIALS_KEY, credentials_pane, kind_word};
pub use intent::{CredentialsHost, CredentialsIntent, CredentialsRequest, credentials_dispatch};
pub use model::{
    CredentialHealth, CredentialKind, CredentialsAsk, CredentialsLoad, CredentialsPane,
    GrantTarget, HeldCredential, SecretValue,
};
pub use rules::{CredentialField, CredentialProblem, Existing, credential_problems, existing};
