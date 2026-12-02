//! Opening the client's surfaces: the sign-in (or the session the app
//! already holds), then the session, then every feature the applied manifest
//! admits, each feature on its own task. No lock is held across an await:
//! a watch delivers the current state at once, and the callback takes the
//! same lock.

use std::sync::Arc;

use systemprompt_mobile::{Feature, MobileError};

use super::device::{Browser, INSTANCE_KEY, Kept};
use super::{Inner, Sink, Update};
use crate::bind::error_words;

pub(super) async fn start(inner: Arc<Inner>) -> Result<(), MobileError> {
    if inner.app.session().is_ok() {
        return session(inner).await;
    }
    let browser = Arc::new(Browser(Arc::clone(&inner.platform)));
    let sign_in = match inner.app.sign_in(inner.options.clone(), browser) {
        Ok(sign_in) => sign_in,
        Err(error) => {
            inner.push(Update::SignInUnavailable(error_words(&error)));
            return Ok(());
        },
    };
    inner.surfaces().sign_in = Some(Arc::clone(&sign_in));
    inner.hold(sign_in.watch(Sink::of(&inner)).await?);
    if let Some(address) = inner.platform.read_secret(INSTANCE_KEY) {
        sign_in.restore(address).await?;
    }
    Ok(())
}

pub(super) async fn session(inner: Arc<Inner>) -> Result<(), MobileError> {
    if inner.surfaces().session.is_some() {
        return Ok(());
    }
    let session = inner.app.session()?;
    inner.surfaces().session = Some(Arc::clone(&session));
    let address = session.state().instance.address;
    inner.platform.write_secret(INSTANCE_KEY, &address);
    inner.hold(session.watch(Sink::of(&inner)).await?);
    Ok(())
}

#[expect(
    clippy::unused_async,
    reason = "the open functions share one async signature"
)]
pub(super) async fn features(inner: Arc<Inner>) -> Result<(), MobileError> {
    let session = {
        let mut surfaces = inner.surfaces();
        if surfaces.features_open {
            return Ok(());
        }
        surfaces.features_open = true;
        surfaces.session.clone()
    };
    let admission = inner.app.feature_admission()?;
    // Why: each surface opens as its own task so a slow refresh on one never
    // holds the rows of another; no surface reads another's while opening.
    if let Some(session) = session {
        let task = Arc::clone(&inner);
        super::spawn(&inner, async move { home(&task, &session).await });
    }
    for feature in admission.admitted {
        let task = Arc::clone(&inner);
        super::spawn(&inner, async move { feature_surface(&task, feature).await });
    }
    Ok(())
}

async fn home(
    inner: &Arc<Inner>,
    session: &Arc<systemprompt_mobile::Session>,
) -> Result<(), MobileError> {
    let home = session.home()?;
    inner.surfaces().home = Some(Arc::clone(&home));
    inner.hold(home.watch(Sink::of(inner)).await?);
    home.refresh().await
}

async fn feature_surface(inner: &Arc<Inner>, feature: Feature) -> Result<(), MobileError> {
    let app = &inner.app;
    let sink = Sink::of(inner);
    match feature {
        Feature::Approvals => {
            let approvals = app.approvals()?;
            inner.surfaces().approvals = Some(Arc::clone(&approvals));
            inner.hold(approvals.watch(sink).await?);
            approvals.refresh().await
        },
        Feature::Runs => {
            let runs = app.runs()?;
            let list = runs.list()?;
            let schedules = runs.schedules()?;
            {
                let mut surfaces = inner.surfaces();
                surfaces.runs = Some(runs);
                surfaces.run_list = Some(Arc::clone(&list));
                surfaces.schedules = Some(Arc::clone(&schedules));
            }
            inner.hold(list.watch(Arc::<Sink>::clone(&sink)).await?);
            inner.hold(schedules.watch(sink).await?);
            list.refresh().await?;
            schedules.refresh().await
        },
        Feature::Chat => {
            let chat = app.chat()?;
            let history = chat.history()?;
            let agents = chat.agents()?;
            {
                let mut surfaces = inner.surfaces();
                surfaces.chat = Some(chat);
                surfaces.history = Some(Arc::clone(&history));
                surfaces.agents = Some(Arc::clone(&agents));
            }
            inner.hold(history.watch(Arc::<Sink>::clone(&sink)).await?);
            inner.hold(agents.watch(sink).await?);
            agents.refresh().await?;
            history.refresh().await
        },
        Feature::Inbox => {
            let inbox = app.inbox()?;
            inner.surfaces().inbox = Some(Arc::clone(&inbox));
            inner.hold(inbox.watch(sink).await?);
            inner.platform.request_push_token();
            inbox.refresh().await
        },
        Feature::Documents => {
            let documents = app.documents()?;
            let list = documents.list()?;
            {
                let mut surfaces = inner.surfaces();
                surfaces.documents = Some(documents);
                surfaces.document_list = Some(Arc::clone(&list));
            }
            inner.hold(list.watch(sink).await?);
            list.refresh().await
        },
        Feature::Preferences => {
            let preferences = app.preferences(Arc::new(Kept(Arc::clone(&inner.platform))))?;
            inner.surfaces().preferences = Some(Arc::clone(&preferences));
            inner.hold(preferences.watch(sink).await?);
            Ok(())
        },
    }
}
