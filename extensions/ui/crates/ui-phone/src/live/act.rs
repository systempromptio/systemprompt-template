//! Running intents, one after another, each against the surface it names.

use std::sync::Arc;

use systemprompt_harness::client::preferences::ThemeChoice;
use systemprompt_identifiers::{AgentName, ContextId, DocumentId, NotificationId};
use systemprompt_mobile::{KeyTrust, MobileError, MobilePlatform, SignInPath};
use systemprompt_models::documents::client::CommentRequest;
use systemprompt_models::notifications::PushProvider;
use systemprompt_models::sessions::ApprovalDecision;

use super::{Inner, Sink, Surfaces, Update, locked, open};
use crate::bind::error_words;
use crate::model::ThemeWord;
use crate::route::Screen;
use crate::state::Intent;

pub(super) async fn work(inner: Arc<Inner>) {
    loop {
        let next = {
            let mut intents = locked(&inner.intents);
            let next = intents.queued.pop_front();
            if next.is_none() {
                intents.working = false;
            }
            next
        };
        let Some(intent) = next else {
            return;
        };
        if let Err(error) = run(&inner, intent).await {
            inner.push(Update::Failed(error_words(&error)));
        }
    }
}

pub(super) fn surface<T>(
    inner: &Inner,
    pick: impl FnOnce(&Surfaces) -> Option<&Arc<T>>,
) -> Result<Arc<T>, MobileError> {
    pick(&inner.surfaces())
        .cloned()
        .ok_or(MobileError::NotFound)
}

pub(super) fn id<T, E>(parsed: Result<T, E>) -> Result<T, MobileError> {
    parsed.map_err(|_unparsable| MobileError::NotFound)
}

async fn sign_in(inner: &Arc<Inner>, intent: Intent) -> Result<(), MobileError> {
    match intent {
        Intent::SubmitAddress(address) => {
            let sign_in = surface(inner, |s| s.sign_in.as_ref())?;
            match sign_in.enter_address(address.clone()).await {
                Err(MobileError::CleartextRefused) => {
                    inner.push(Update::CleartextRefused(address));
                    Ok(())
                },
                done => done,
            }
        },
        Intent::ChooseBrowser => {
            surface(inner, |s| s.sign_in.as_ref())?
                .choose_path(SignInPath::Browser)
                .await
        },
        Intent::ChoosePairing => {
            surface(inner, |s| s.sign_in.as_ref())?
                .choose_path(SignInPath::PairingCode)
                .await
        },
        Intent::PairingCode(code) => {
            surface(inner, |s| s.sign_in.as_ref())?
                .pairing_code(code)
                .await
        },
        Intent::BrowserReturned(redirect) => {
            surface(inner, |s| s.sign_in.as_ref())?
                .browser_redirect(redirect)
                .await
        },
        Intent::SignInBack => surface(inner, |s| s.sign_in.as_ref())?.back().await,
        Intent::TrustKey => {
            let session = surface(inner, |s| s.session.as_ref())?;
            match session.state().trust {
                KeyTrust::Changed { .. } => session.accept_changed_key().await,
                _ => session.accept_key().await,
            }
        },
        _ => Ok(()),
    }
}

async fn run(inner: &Arc<Inner>, intent: Intent) -> Result<(), MobileError> {
    match intent {
        intent @ (Intent::SubmitAddress(_)
        | Intent::ChooseBrowser
        | Intent::ChoosePairing
        | Intent::PairingCode(_)
        | Intent::BrowserReturned(_)
        | Intent::SignInBack
        | Intent::TrustKey) => sign_in(inner, intent).await,
        Intent::Refresh(screen) => refresh(inner, &screen).await,
        Intent::OpenApproval(call) => surface(inner, |s| s.approvals.as_ref())?.open(call).await,
        Intent::CloseApproval => {
            surface(inner, |s| s.approvals.as_ref())?
                .release_opened()
                .await
        },
        Intent::Decide { id: call, allow } => {
            let decision = if allow {
                ApprovalDecision::Allow
            } else {
                ApprovalDecision::Deny { feedback: None }
            };
            surface(inner, |s| s.approvals.as_ref())?
                .decide(call, decision)
                .await
        },
        Intent::AllowForSession(call) => {
            surface(inner, |s| s.approvals.as_ref())?
                .decide(call, ApprovalDecision::AllowForSession)
                .await
        },
        Intent::OpenRun(context) => open_run(inner, context).await,
        Intent::CloseRun => {
            let mut surfaces = inner.surfaces();
            surfaces.run = None;
            let watch = surfaces.detail_watches.run.take();
            drop(surfaces);
            if let Some(watch) = watch {
                watch.cancel();
            }
            Ok(())
        },
        Intent::CancelRun => surface(inner, |s| s.run.as_ref())?.cancel().await,
        Intent::SteerRun(text) => surface(inner, |s| s.run.as_ref())?.steer(text).await,
        Intent::MoreRuns => surface(inner, |s| s.run_list.as_ref())?.next_page().await,
        Intent::StartChat(agent) => {
            let agent = id(AgentName::try_new(agent))?;
            let conversation = surface(inner, |s| s.chat.as_ref())?.start(agent)?;
            follow_conversation(inner, conversation).await
        },
        Intent::OpenChat(context) => {
            let chat = surface(inner, |s| s.chat.as_ref())?;
            let conversation = chat.open(context).await?;
            follow_conversation(inner, conversation).await
        },
        Intent::ChatSend(text) => {
            let conversation = surface(inner, |s| s.conversation.as_ref())?;
            conversation.edit(text).await?;
            conversation.send().await
        },
        Intent::ChatStop => surface(inner, |s| s.conversation.as_ref())?.stop().await,
        Intent::ChatRetry => surface(inner, |s| s.conversation.as_ref())?.retry().await,
        intent @ (Intent::FilterRuns(_)
        | Intent::StartRun { .. }
        | Intent::CreateSchedule { .. }
        | Intent::PauseSchedule(_)
        | Intent::ResumeSchedule(_)
        | Intent::RunScheduleNow(_)) => super::runs::act(inner, intent).await,
        Intent::Library(intent) => super::library::run(inner, intent).await,
        intent => library(inner, intent).await,
    }
}

async fn library(inner: &Arc<Inner>, intent: Intent) -> Result<(), MobileError> {
    match intent {
        Intent::MarkRead(notification) => {
            let notification = id(NotificationId::try_new(notification))?;
            surface(inner, |s| s.inbox.as_ref())?
                .mark_read(vec![notification])
                .await
        },
        Intent::MarkAllRead => surface(inner, |s| s.inbox.as_ref())?.mark_all_read().await,
        Intent::OpenDocument(document) => {
            let document = id(DocumentId::try_new(document))?;
            let view = surface(inner, |s| s.documents.as_ref())?.open(document)?;
            let watch = view.watch(Sink::of(inner)).await?;
            {
                let mut surfaces = inner.surfaces();
                surfaces.document = Some(Arc::clone(&view));
                if let Some(old) = surfaces.detail_watches.document.replace(watch) {
                    old.cancel();
                }
            }
            view.refresh().await
        },
        Intent::Comment(body) => {
            surface(inner, |s| s.document.as_ref())?
                .comment(CommentRequest {
                    body,
                    anchor: None,
                    parent_id: None,
                    mention_options: Vec::new(),
                })
                .await
        },
        Intent::SetTheme(theme) => {
            let choice = match theme {
                ThemeWord::System => ThemeChoice::System,
                ThemeWord::Light => ThemeChoice::Light,
                ThemeWord::Dark => ThemeChoice::Dark,
            };
            surface(inner, |s| s.preferences.as_ref())?
                .set_theme(choice)
                .await
        },
        Intent::SetNotifications(on) => {
            surface(inner, |s| s.preferences.as_ref())?
                .set_notifications(on)
                .await
        },
        Intent::PushToken(token) => {
            let provider = match inner.app.facts().platform {
                MobilePlatform::Ios => PushProvider::Apns,
                MobilePlatform::Android => PushProvider::Fcm,
            };
            surface(inner, |s| s.inbox.as_ref())?
                .register_push_token(provider, token)
                .await
        },
        Intent::SignOut => sign_out(inner).await,
        intent => super::browse::run(inner, intent).await,
    }
}

async fn refresh(inner: &Arc<Inner>, screen: &Screen) -> Result<(), MobileError> {
    match screen {
        Screen::Approvals => surface(inner, |s| s.approvals.as_ref())?.refresh().await,
        Screen::Runs => surface(inner, |s| s.run_list.as_ref())?.refresh().await,
        Screen::Schedules | Screen::Schedule(_) => {
            surface(inner, |s| s.schedules.as_ref())?.refresh().await
        },
        Screen::Inbox => surface(inner, |s| s.inbox.as_ref())?.refresh().await,
        Screen::Documents => {
            surface(inner, |s| s.document_list.as_ref())?
                .refresh()
                .await
        },
        Screen::Home => surface(inner, |s| s.home.as_ref())?.refresh().await,
        Screen::Run(_) => surface(inner, |s| s.run.as_ref())?.refresh().await,
        Screen::Document(_) => surface(inner, |s| s.document.as_ref())?.refresh().await,
        Screen::Chat => surface(inner, |s| s.history.as_ref())?.refresh().await,
        Screen::SignIn
        | Screen::Approval(_)
        | Screen::StartRun
        | Screen::NewSchedule
        | Screen::Preferences
        | Screen::Setting(_)
        | Screen::Library
        | Screen::LibraryDocument(_)
        | Screen::Knowledge
        | Screen::KnowledgeDocument(_)
        | Screen::Remote => Ok(()),
    }
}

async fn open_run(inner: &Arc<Inner>, context: ContextId) -> Result<(), MobileError> {
    let run = surface(inner, |s| s.runs.as_ref())?.open(context).await?;
    let watch = run.watch(Sink::of(inner)).await?;
    let mut surfaces = inner.surfaces();
    surfaces.run = Some(run);
    let old = surfaces.detail_watches.run.replace(watch);
    drop(surfaces);
    if let Some(old) = old {
        old.cancel();
    }
    Ok(())
}

async fn follow_conversation(
    inner: &Arc<Inner>,
    conversation: Arc<systemprompt_mobile::ChatConversation>,
) -> Result<(), MobileError> {
    let watch = conversation.watch(Sink::of(inner)).await?;
    let mut surfaces = inner.surfaces();
    surfaces.conversation = Some(conversation);
    let old = surfaces.detail_watches.conversation.replace(watch);
    drop(surfaces);
    if let Some(old) = old {
        old.cancel();
    }
    Ok(())
}

async fn sign_out(inner: &Arc<Inner>) -> Result<(), MobileError> {
    surface(inner, |s| s.session.as_ref())?.sign_out().await?;
    *inner.surfaces() = Surfaces::default();
    locked(&inner.watches).clear();
    inner.push(Update::SignedOut);
    open::start(Arc::clone(inner)).await
}
