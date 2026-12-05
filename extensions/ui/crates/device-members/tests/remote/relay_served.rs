//! A relay served on a real loopback port over the in-memory store, with the
//! deployment token authority that signs its people's tokens.

use std::net::SocketAddr;
use std::sync::Arc;

use systemprompt::identifiers::{AccessTokenId, SessionId, UserId};
use systemprompt::models::auth::{
    AuthenticatedUser, JwtAudience, Permission, TokenAuthority, UserJwtRequest,
};
use systemprompt::security::jwt::DeploymentTokenAuthority;
use systemprompt::security::keys::{SigningKeys, TokenSigningKey};
use systemprompt::traits::BackgroundTasks;
use systemprompt_relay::RelayLimits;
use systemprompt_relay_entry::{RelayHttpState, relay_router};

use crate::remote::relay_store::MemoryStore;

const ISSUER: &str = "https://relay.test";

pub(crate) struct Served {
    pub(crate) addr: SocketAddr,
    authority: Arc<DeploymentTokenAuthority>,
}

fn user(name: &str) -> UserId {
    UserId::try_new(name).expect("a user id")
}

pub(crate) async fn serve(users: &[&str], limits: RelayLimits) -> Served {
    let key = TokenSigningKey::generate_ed25519().expect("generate an Ed25519 key");
    let keys = SigningKeys::new(key, &[7; 32]).expect("build signing keys");
    let authority = Arc::new(DeploymentTokenAuthority::new(keys, ISSUER));
    let store = Arc::new(MemoryStore::default());
    for name in users {
        store.add_user(&user(name));
    }
    let signer: Arc<dyn TokenAuthority> = Arc::<DeploymentTokenAuthority>::clone(&authority);
    let state = RelayHttpState::builder(
        Arc::<MemoryStore>::clone(&store),
        store,
        signer,
        BackgroundTasks::new(),
    )
    .limits(limits)
    .build()
    .expect("valid limits");
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind a loopback port");
    let addr = listener.local_addr().expect("a local address");
    let app = relay_router(state);
    tokio::spawn(async move {
        axum::serve(listener, app).await.expect("serve the relay");
    });
    Served { addr, authority }
}

impl Served {
    pub(crate) fn desktop_token(&self, name: &str) -> String {
        let permissions = vec![Permission::User];
        self.authority
            .mint_user_jwt(&UserJwtRequest {
                user: AuthenticatedUser::new(
                    user(name),
                    name.to_owned(),
                    format!("{name}@example.test"),
                    permissions.clone(),
                ),
                session_id: SessionId::generate(),
                jti: AccessTokenId::generate(),
                permissions,
                audience: vec![JwtAudience::Bridge, JwtAudience::Mcp],
                ttl: chrono::Duration::minutes(30),
                client_id: None,
                purpose: None,
                plugin_id: None,
                interaction: None,
                browser_session: false,
                ui_session: false,
                auth_time: None,
            })
            .expect("mint a token")
    }
}
