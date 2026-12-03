//! Opening the client's surfaces: the sign-in (or the session the app
//! already holds), then the session, then every feature the applied manifest
//! admits, each feature on its own task. No lock is held across an await:
//! a watch delivers the current state at once, and the callback takes the
//! same lock.

use std::sync::Arc;

use systemprompt_mobile::{
    AgentDirectory, Approvals, ChatHistory, DocumentList, Feature, Inbox, MobileError, Preferences,
    RunList, RunSchedules,
};

use super::device::{Browser, INSTANCE_KEY, Kept};
use super::{Inner, Sink, Surfaces, Update, locked};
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
    if let Some(address) = inner.platform.read_kept(INSTANCE_KEY) {
        sign_in.restore(address).await?;
    }
    Ok(())
}

// Why: a session that ended, by the person's sign-out or by the instance
// (a revoked device, a refused credential), leaves none of its surfaces
// behind and opens the sign-in again. Only the caller that still finds the
// session restarts, so a sign-out and the snapshot saying it start one
// sign-in, not two.
pub(super) async fn restart(inner: Arc<Inner>) -> Result<(), MobileError> {
    {
        let mut surfaces = inner.surfaces();
        if surfaces.session.is_none() {
            return Ok(());
        }
        *surfaces = Surfaces::default();
    }
    locked(&inner.watches).clear();
    inner.push(Update::SignedOut);
    start(inner).await
}

pub(super) async fn session(inner: Arc<Inner>) -> Result<(), MobileError> {
    if inner.surfaces().session.is_some() {
        return Ok(());
    }
    let session = inner.app.session()?;
    inner.surfaces().session = Some(Arc::clone(&session));
    let address = session.state().instance.address;
    inner.platform.write_kept(INSTANCE_KEY, &address);
    inner.hold(session.watch(Sink::of(&inner)).await?);
    Ok(())
}

// Why: every admitted surface is kept before the session's admission reaches
// the UI thread, so no press can arrive ahead of the handle it needs; only
// the watching and the first read of each surface run as tasks.
pub(super) fn features(inner: &Arc<Inner>) -> Result<(), MobileError> {
    let session = {
        let mut surfaces = inner.surfaces();
        if surfaces.features_open {
            return Ok(());
        }
        surfaces.features_open = true;
        surfaces.session.clone()
    };
    let admission = inner.app.feature_admission()?;
    let opened = admission
        .admitted
        .into_iter()
        .map(|feature| keep(inner, feature))
        .collect::<Result<Vec<_>, _>>()?;
    // Why: each surface starts as its own task so a slow refresh on one never
    // holds the rows of another; no surface reads another's while starting.
    if let Some(session) = session {
        let task = Arc::clone(inner);
        super::spawn(inner, async move { home(&task, &session).await });
    }
    for surface in opened {
        let task = Arc::clone(inner);
        super::spawn(inner, async move { follow(&task, surface).await });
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

// Why: a surface kept in `Surfaces`, on its way to being watched and read.
enum Opened {
    Approvals(Arc<Approvals>),
    Runs(Arc<RunList>, Arc<RunSchedules>),
    Chat(Arc<ChatHistory>, Arc<AgentDirectory>),
    Inbox(Arc<Inbox>),
    Documents(Arc<DocumentList>),
    Preferences(Arc<Preferences>),
}

fn keep(inner: &Arc<Inner>, feature: Feature) -> Result<Opened, MobileError> {
    let app = &inner.app;
    Ok(match feature {
        Feature::Approvals => {
            let approvals = app.approvals()?;
            inner.surfaces().approvals = Some(Arc::clone(&approvals));
            Opened::Approvals(approvals)
        },
        Feature::Runs => {
            let runs = app.runs()?;
            let list = runs.list()?;
            let schedules = runs.schedules()?;
            let mut surfaces = inner.surfaces();
            surfaces.runs = Some(runs);
            surfaces.run_list = Some(Arc::clone(&list));
            surfaces.schedules = Some(Arc::clone(&schedules));
            drop(surfaces);
            Opened::Runs(list, schedules)
        },
        Feature::Chat => {
            let chat = app.chat()?;
            let history = chat.history()?;
            let agents = chat.agents()?;
            let mut surfaces = inner.surfaces();
            surfaces.chat = Some(chat);
            surfaces.history = Some(Arc::clone(&history));
            surfaces.agents = Some(Arc::clone(&agents));
            drop(surfaces);
            Opened::Chat(history, agents)
        },
        Feature::Inbox => {
            let inbox = app.inbox()?;
            inner.surfaces().inbox = Some(Arc::clone(&inbox));
            Opened::Inbox(inbox)
        },
        Feature::Documents => {
            let documents = app.documents()?;
            let list = documents.list()?;
            let mut surfaces = inner.surfaces();
            surfaces.documents = Some(documents);
            surfaces.document_list = Some(Arc::clone(&list));
            drop(surfaces);
            Opened::Documents(list)
        },
        Feature::Preferences => {
            let preferences = app.preferences(Arc::new(Kept(Arc::clone(&inner.platform))))?;
            inner.surfaces().preferences = Some(Arc::clone(&preferences));
            Opened::Preferences(preferences)
        },
    })
}

// Why: the agent directory read again, wherever a screen is about to offer
// agents (home, the picker, a run's or a schedule's form), so the list a
// person chooses from is the instance's current one. A phone the instance
// does not admit chat on has no directory to read.
pub(super) async fn agents(inner: &Arc<Inner>) -> Result<(), MobileError> {
    let directory = inner.surfaces().agents.clone();
    match directory {
        Some(directory) => directory.refresh().await,
        None => Ok(()),
    }
}

async fn follow(inner: &Arc<Inner>, surface: Opened) -> Result<(), MobileError> {
    let sink = Sink::of(inner);
    match surface {
        Opened::Approvals(approvals) => {
            inner.hold(approvals.watch(sink).await?);
            approvals.refresh().await
        },
        Opened::Runs(list, schedules) => {
            inner.hold(list.watch(Arc::<Sink>::clone(&sink)).await?);
            inner.hold(schedules.watch(sink).await?);
            list.refresh().await?;
            schedules.refresh().await
        },
        Opened::Chat(history, agents) => {
            inner.hold(history.watch(Arc::<Sink>::clone(&sink)).await?);
            inner.hold(agents.watch(sink).await?);
            let listed = agents.refresh().await;
            history.refresh().await?;
            listed
        },
        Opened::Inbox(inbox) => {
            inner.hold(inbox.watch(sink).await?);
            inner.platform.request_push_token();
            inbox.refresh().await
        },
        Opened::Documents(list) => {
            inner.hold(list.watch(sink).await?);
            list.refresh().await
        },
        Opened::Preferences(preferences) => {
            inner.hold(preferences.watch(sink).await?);
            Ok(())
        },
    }
}
