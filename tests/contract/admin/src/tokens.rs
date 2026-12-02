//! Credentials the suite presents, and the request authenticator that admits
//! exactly those.
//!
//! The admin handlers verify every bearer through the injected
//! `DynRequestAuthenticator`. The suite injects one shared
//! [`StubAuthenticator`], so a token minted anywhere in the suite validates
//! under the audiences it was issued for and no other.

use std::sync::{Arc, OnceLock};

use systemprompt::identifiers::SessionId;
use systemprompt::models::auth::{DynRequestAuthenticator, JwtAudience, Permission};
pub(crate) use template_test_common::auth::Grant;
use template_test_common::auth::StubAuthenticator;

fn stub() -> &'static StubAuthenticator {
    static STUB: OnceLock<StubAuthenticator> = OnceLock::new();
    STUB.get_or_init(StubAuthenticator::default)
}

pub(crate) fn issue(grant: &Grant<'_>) -> String {
    stub().issue(grant)
}

pub(crate) fn session_of(token: &str) -> SessionId {
    stub().session_of(token)
}

pub(crate) fn authenticator() -> DynRequestAuthenticator {
    Arc::new(stub().clone())
}

// The hook endpoints validate against `aud=hook`, which no session token in
// [`crate::principal`] carries, so a case can also mint the *wrong* token on
// purpose and prove the validator rejects it.
pub(crate) struct TokenSpec<'a> {
    pub subject: &'a str,
    pub audiences: Vec<JwtAudience>,
    pub scopes: Vec<Permission>,
}

impl<'a> TokenSpec<'a> {
    pub(crate) fn hook(subject: &'a str) -> Self {
        Self {
            subject,
            audiences: vec![JwtAudience::Hook],
            scopes: vec![Permission::HookTrack, Permission::HookGovern],
        }
    }

    // `validate_plugin_jwt` checks the audience and nothing else, and the
    // resource audience is one no minter in core produces.
    pub(crate) fn plugin(subject: &'a str) -> Self {
        Self {
            subject,
            audiences: vec![JwtAudience::Resource("plugin".to_owned())],
            scopes: Vec::new(),
        }
    }
}

pub(crate) fn mint(spec: &TokenSpec<'_>) -> String {
    issue(&Grant {
        subject: spec.subject,
        email: "hook@contract.test",
        permission: Permission::User,
        scopes: spec.scopes.clone(),
        audiences: spec.audiences.clone(),
        roles: vec!["user".to_owned()],
    })
}
