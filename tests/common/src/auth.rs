//! A request authenticator that admits exactly the tokens a suite issued.
//!
//! Each token maps to fixed claims and the audiences it was issued for. A
//! token never issued, or presented under an audience it does not carry, is
//! refused as a real one would be, so an authenticator holding no tokens
//! refuses every request. Role membership read by the admin middleware still
//! comes from the `users` rows a suite seeds.

use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex};

use systemprompt::identifiers::{JwtToken, SessionId, UserId};
use systemprompt::models::auth::{JwtAudience, JwtUserContext, Permission, RequestAuthenticator};
use systemprompt::models::execution::context::{ContextExtractionError, RequestContext};
use systemprompt::traits::AuthUser;

#[derive(Debug)]
pub struct Grant<'a> {
    pub subject: &'a str,
    pub email: &'a str,
    pub permission: Permission,
    pub scopes: Vec<Permission>,
    pub audiences: Vec<JwtAudience>,
    pub roles: Vec<String>,
}

#[derive(Debug)]
struct Issued {
    audiences: Vec<JwtAudience>,
    context: JwtUserContext,
    user: AuthUser,
}

#[derive(Debug, Clone, Default)]
pub struct StubAuthenticator {
    tokens: Arc<Mutex<HashMap<String, Issued>>>,
}

impl StubAuthenticator {
    pub fn insert(&self, token: impl Into<String>, grant: &Grant<'_>) {
        let now = chrono::Utc::now().timestamp();
        let user_id = UserId::new(grant.subject);
        let context = JwtUserContext {
            user_id: user_id.clone(),
            session_id: SessionId::new(uuid::Uuid::new_v4().to_string()),
            role: grant.permission,
            scope: grant.scopes.clone(),
            user_type: grant.permission.as_user_type(),
            client_id: None,
            act_chain: Vec::new(),
            attributes: BTreeMap::new(),
            jti: None,
            exp: now + 3600,
            purpose: None,
            interaction: None,
            browser_session: true,
            ui_session: false,
            auth_time: now,
        };
        let user = AuthUser {
            id: user_id,
            name: grant.subject.to_owned(),
            email: grant.email.to_owned(),
            roles: grant.roles.clone(),
            is_active: true,
            is_service_account: false,
        };
        self.tokens
            .lock()
            .expect("the token table is not poisoned")
            .insert(
                token.into(),
                Issued {
                    audiences: grant.audiences.clone(),
                    context,
                    user,
                },
            );
    }

    pub fn issue(&self, grant: &Grant<'_>) -> String {
        let token = format!("stub-{}", uuid::Uuid::new_v4().simple());
        self.insert(token.clone(), grant);
        token
    }

    #[must_use]
    pub fn session_of(&self, token: &str) -> SessionId {
        self.tokens
            .lock()
            .expect("the token table is not poisoned")
            .get(token)
            .map(|issued| issued.context.session_id.clone())
            .expect("the token was issued by this authenticator")
    }
}

fn refused(token: &JwtToken) -> ContextExtractionError {
    ContextExtractionError::InvalidToken(format!("{} was not issued", token.as_str()).into())
}

#[async_trait::async_trait]
impl RequestAuthenticator for StubAuthenticator {
    async fn authenticate(
        &self,
        _headers: &http::HeaderMap,
        _audiences: &[JwtAudience],
    ) -> Result<RequestContext, ContextExtractionError> {
        Err(ContextExtractionError::MissingAuthHeader)
    }

    async fn decode_for_audiences(
        &self,
        token: &JwtToken,
        audiences: &[JwtAudience],
    ) -> Result<(JwtUserContext, AuthUser), ContextExtractionError> {
        self.tokens
            .lock()
            .expect("the token table is not poisoned")
            .get(token.as_str())
            .filter(|issued| issued.audiences.iter().any(|aud| audiences.contains(aud)))
            .map(|issued| (issued.context.clone(), issued.user.clone()))
            .ok_or_else(|| refused(token))
    }

    async fn decode_for_gateway(
        &self,
        token: &JwtToken,
    ) -> Result<(JwtUserContext, AuthUser), ContextExtractionError> {
        Err(refused(token))
    }

    fn signed_purpose(&self, _token: &JwtToken) -> Option<String> {
        None
    }

    async fn load_user(
        &self,
        _user_id: &UserId,
        _route_context: &str,
    ) -> Result<AuthUser, ContextExtractionError> {
        Err(ContextExtractionError::MissingAuthHeader)
    }
}
