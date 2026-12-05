//! The Brain over core's scripted instance: a brain the instance reports
//! off is drawn Disabled with its reason on its row, and accepting and
//! rejecting a real pending proposal decides it on the instance and takes
//! it off the queue the page reads back.

use std::future::Future;
use std::pin::Pin;
use std::time::Duration;

use systemprompt_device::client::{
    CredentialError, CredentialSource, Freshness, HttpClient, SpClient,
};
use systemprompt_device::protocol::Jwt;
use systemprompt_harness::client::screen::brain::Availability;
use systemprompt_harness::extension::{BackgroundService, CancellationToken};
use systemprompt_harness::members::brain::{BrainClient, BrainProbe, BrainService, BrainStatus};
use systemprompt_models::brain::ProposalStatus;
use systemprompt_scripted_instance::{ScriptedInstance, ScriptedInstanceBuilder};
use systemprompt_ui_views::brain::BrainIntent;

use super::super::destinations::brain::{self, BrainEvent, ID};
use super::super::{Effect, Event, LiveApp};
use super::signed_in;

const SETTLE_TRIES: usize = 200;
const SETTLE_PAUSE: Duration = Duration::from_millis(25);
const PAT_ROUTE: &str = "/v1/auth/bridge/pat";

// Why: the session token the instance minted for its PAT, handed out as is;
// written out as async_trait expands the trait, which this crate does not
// depend on.
struct Session(Jwt);

impl CredentialSource for Session {
    fn jwt<'life0, 'async_trait>(
        &'life0 self,
        _freshness: Freshness,
    ) -> Pin<Box<dyn Future<Output = Result<Jwt, CredentialError>> + Send + 'async_trait>>
    where
        'life0: 'async_trait,
        Self: 'async_trait,
    {
        let jwt = self.0.clone();
        Box::pin(async move { Ok(jwt) })
    }

    fn rejected<'life0, 'async_trait>(
        &'life0 self,
    ) -> Pin<Box<dyn Future<Output = ()> + Send + 'async_trait>>
    where
        'life0: 'async_trait,
        Self: 'async_trait,
    {
        Box::pin(async {})
    }
}

struct Rig {
    runtime: tokio::runtime::Runtime,
    instance: ScriptedInstance,
    service: BrainService,
    cancel: CancellationToken,
}

impl Drop for Rig {
    fn drop(&mut self) {
        self.cancel.cancel();
    }
}

pub(super) async fn session(instance: &ScriptedInstance) -> Jwt {
    let answer = reqwest::Client::new()
        .post(format!("{}{PAT_ROUTE}", instance.base_url()))
        .bearer_auth(instance.pat().as_str())
        .send()
        .await
        .unwrap_or_else(|e| panic!("{e}"))
        .bytes()
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    let body: serde_json::Value = serde_json::from_slice(&answer).unwrap_or_else(|e| panic!("{e}"));
    let token = body["token"].as_str().unwrap_or_else(|| panic!("{body}"));
    Jwt::new(token).unwrap_or_else(|e| panic!("{e}"))
}

// Why: the brain service attached to the instance as the host attaches it,
// with its probe running until it has asked whether the brain is enabled.
fn rig(builder: ScriptedInstanceBuilder) -> Rig {
    // Why: discard-ok: another test may have installed the provider first.
    let _installed = rustls::crypto::ring::default_provider().install_default();
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .unwrap_or_else(|e| panic!("{e}"));
    let cancel = CancellationToken::new();
    let (instance, service) = runtime.block_on(async {
        let instance = builder.start().await.unwrap_or_else(|e| panic!("{e}"));
        let jwt = session(&instance).await;
        let http = HttpClient::new(
            "harness-brain-tests/0.0.0",
            systemprompt_identifiers::HostId::new("harness"),
        )
        .unwrap_or_else(|e| panic!("{e}"));
        let account =
            SpClient::new(instance.base_url(), http.clone()).unwrap_or_else(|e| panic!("{e}"));
        let service = BrainService::new(http.clone());
        service.attach(BrainClient::new(
            &account,
            http,
            std::sync::Arc::new(Session(jwt)),
        ));
        let probe = BrainProbe::new(service.clone());
        let token = cancel.clone();
        drop(tokio::spawn(async move { probe.run(token).await }));
        for _ in 0..SETTLE_TRIES {
            if service.status() != BrainStatus::Checking {
                break;
            }
            tokio::time::sleep(SETTLE_PAUSE).await;
        }
        (instance, service)
    });
    Rig {
        runtime,
        instance,
        service,
        cancel,
    }
}

impl Rig {
    // Why: the service's feed as the host's subscriber delivers it.
    fn feed(&self, app: &mut LiveApp) {
        app.on(Event::Brain(BrainEvent::Feed(self.service.feed())));
    }

    // Why: every Brain effect the app asked for, carried out on the
    // instance and its answer handed back, until the app asks for none.
    fn drain(&self, app: &mut LiveApp) {
        for _ in 0..SETTLE_TRIES {
            let asked: Vec<_> = app
                .take_effects()
                .into_iter()
                .filter_map(|effect| match effect {
                    Effect::Brain(effect) => Some(effect),
                    _ => None,
                })
                .collect();
            if asked.is_empty() {
                return;
            }
            for effect in asked {
                let heard = self
                    .runtime
                    .block_on(brain::run(self.service.clone(), effect));
                app.on(heard);
            }
        }
    }
}

fn admitted(rig: &Rig) -> LiveApp {
    let mut app = signed_in();
    app.on(Event::Enabled(Some(vec![ID.to_owned()])));
    rig.feed(&mut app);
    rig.drain(&mut app);
    app
}

fn first_card(app: &LiveApp) -> systemprompt_ui_views::transcript::RowRef {
    app.brain
        .model(true, chrono::Utc::now())
        .queue
        .cards
        .ready()
        .and_then(|cards| cards.first())
        .map_or_else(
            || panic!("a pending proposal is listed"),
            |card| card.id.clone(),
        )
}

#[test]
fn a_brain_the_instance_reports_off_is_disabled_with_its_reason() {
    let rig = rig(ScriptedInstance::builder().brain_disabled());
    assert_eq!(rig.service.status(), BrainStatus::Disabled);
    let app = admitted(&rig);
    assert_eq!(app.brain.availability(true), Availability::Disabled);
    assert_eq!(
        app.brain.model(true, chrono::Utc::now()).availability,
        Availability::Disabled
    );
    assert!(
        brain::entry(&app).is_some_and(|d| d.unavailable.is_some()),
        "the row says why the Brain is off"
    );
}

#[test]
fn accepting_and_rejecting_decide_real_proposals_and_the_queue_follows() {
    let rig = rig(ScriptedInstance::builder()
        .brain_proposal("Acme invoices quarterly")
        .brain_proposal("Acme pays by card"));
    assert_eq!(rig.service.status(), BrainStatus::Enabled);
    let mut app = admitted(&rig);
    assert_eq!(app.brain.inbox.open_count(), 2);

    let card = first_card(&app);
    brain::intent(&mut app, BrainIntent::Accept(card));
    rig.drain(&mut app);
    assert_eq!(
        app.brain.inbox.open_count(),
        1,
        "the accepted one left the queue"
    );

    let card = first_card(&app);
    brain::intent(&mut app, BrainIntent::Reject(card));
    rig.drain(&mut app);
    assert_eq!(
        app.brain.inbox.open_count(),
        0,
        "the rejected one left the queue"
    );
    assert_eq!(brain::entry(&app).and_then(|d| d.count), None);

    let decided: Vec<_> = rig
        .instance
        .brain_proposals()
        .into_iter()
        .map(|p| p.status)
        .collect();
    assert!(decided.contains(&ProposalStatus::Approved), "{decided:?}");
    assert!(decided.contains(&ProposalStatus::Rejected), "{decided:?}");
}
