//! The person at this computer, beside the agent credential.
//!
//! The engine, its tools and the projected MCP servers act with the
//! account's bridge credential, which the instance treats as an agent. The
//! person's own Drive from the window (reading, editing with others,
//! commenting, accepting or rejecting a proposal, sharing, renaming, moving,
//! trashing and restoring, a new folder) goes through the person's UI
//! session when the device-link sign-in opened one, so what the person types
//! lands as theirs and not as an agent's.
//!
//! [`PersonDrive`] is taken from the accounts once, right after they open and
//! before the extension context is built, and is held only in the host's
//! [`Services`](super::services::Services); nothing the engine, an
//! extension, a tool or the MCP projection is handed can reach it, and a
//! later take from the same accounts gets nothing. With no session held (a
//! PAT sign-in, an instance that declares no `person_ui` client) an act uses
//! the agent client, and the instance's refusal shows as it always has: the
//! card falls back to reviewing in the browser. Whether a Drive act is
//! offered at all stays the instance's enablement.
//!
//! The client below must match the `person_ui` client the instance declares
//! (`services/identity/harness-person-ui.yaml` in the template).

use systemprompt_device::accounts::{Accounts, AccountsSnapshot};
use systemprompt_device::client::{Freshness, HttpClient, PersonUiClient};
use systemprompt_device_members::drive::{DriveHandle, DriveWithheld};
use systemprompt_drive::client::DriveClient;
use systemprompt_harness::person::PersonSession;
use systemprompt_identifiers::ClientId;
use tokio::sync::watch;

use super::Event;
use super::runner::ServiceLink;
use super::work::WorkEvent;

const CLIENT_ID: &str = "harness-person-ui";
const REDIRECT_URI: &str = "http://127.0.0.1/person-ui/callback";
const SCOPE: &str = "user";

#[must_use]
pub fn person_ui_client() -> PersonUiClient {
    PersonUiClient {
        client_id: ClientId::new(CLIENT_ID),
        redirect_uri: REDIRECT_URI.to_owned(),
        scope: SCOPE.to_owned(),
    }
}

/// The person's UI session as only the host holds it. Cheap to clone.
#[derive(Debug, Clone, Default)]
pub struct PersonDrive {
    session: Option<PersonSession>,
}

impl PersonDrive {
    #[must_use]
    pub fn take(accounts: &Accounts, http: HttpClient) -> Self {
        Self {
            session: PersonSession::take(accounts, http, person_ui_client()),
        }
    }

    #[must_use]
    pub fn is_held(&self) -> bool {
        self.session.as_ref().is_some_and(PersonSession::is_held)
    }

    // Why: the instance's enablement decides first, as for every Drive call;
    // with no person client the agent's answers and the instance refuses it.
    pub fn client(&self, handle: &DriveHandle) -> Result<DriveClient, DriveWithheld> {
        let agent = handle.client()?;
        Ok(self
            .session
            .as_ref()
            .and_then(|session| session.drive().ok())
            .unwrap_or(agent))
    }

    // Why: the person's ui-session token for a write the Drive client has
    // no verb for; none when no session is held or it cannot be renewed.
    pub async fn bearer(&self, margin: std::time::Duration) -> Option<String> {
        let client = self.session.as_ref()?.client().ok()?;
        client
            .credentials()
            .jwt(Freshness::ValidFor(margin))
            .await
            .ok()
            .map(|jwt| jwt.expose().to_owned())
    }

    #[must_use]
    pub fn changes(&self) -> Option<watch::Receiver<AccountsSnapshot>> {
        self.session.as_ref().map(PersonSession::changes)
    }
}

impl ServiceLink {
    // Why: a sign-in that opens the person's session, a renewal that ends it
    // and a sign-out all change the accounts; the window hears only whether
    // the session is held, once per change of it.
    pub(super) fn follow_person(&'static self) {
        let person = self.services.person.clone();
        let Some(mut changes) = person.changes() else {
            return;
        };
        self.follow_task("person held", async move {
            let mut heard = None;
            loop {
                changes.borrow_and_update();
                let held = person.is_held();
                if heard != Some(held) {
                    heard = Some(held);
                    self.post(Event::Work(WorkEvent::PersonHeld(held)));
                }
                if changes.changed().await.is_err() {
                    break;
                }
            }
        });
    }
}
