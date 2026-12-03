//! The credentials pane's state and rules: the credentials a person holds
//! for routines (by name and kind, never by value), what a save needs, and
//! how the pane moves with each intent.

pub mod intent;
pub mod model;
pub mod rules;

pub use intent::{CredentialsHost, CredentialsIntent, CredentialsRequest, credentials_dispatch};
pub use model::{
    CredentialHealth, CredentialKind, CredentialsAsk, CredentialsLoad, CredentialsPane,
    GrantTarget, HeldCredential, SecretValue,
};
pub use rules::{CredentialField, CredentialProblem, Existing, credential_problems, existing};
