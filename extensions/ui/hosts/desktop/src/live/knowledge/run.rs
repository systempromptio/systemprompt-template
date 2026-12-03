//! The knowledge effects carried out on the tokio side: a call over a
//! client built for it from the signed-in account (its address and a
//! session token fresh for a minute, as the update feed's is), the system's
//! file dialog, a file streamed into the downloads folder, and the timer
//! that reads the tree again.

use std::sync::atomic::AtomicBool;
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use systemprompt_device::client::Freshness;
use systemprompt_identifiers::SessionToken;
use systemprompt_knowledge_wire::KnowledgeAssetId;
use systemprompt_knowledge_wire::client::KnowledgeClient;
use systemprompt_ui_views::components::theme::rune::{FileDialogOptions, Tx};

use super::super::runner::{ServiceLink, settle};
use super::super::services::Services;
use super::super::{Event, LiveApp};
use super::effect::{KnowledgeEffect, KnowledgeEvent, KnowledgeProblem};
use super::service::{KnowledgeLine, carry};
use super::stream::{StreamStop, kept_path, stream_into};

const TOKEN_MARGIN: Duration = Duration::from_secs(60);

static HTTP: OnceLock<reqwest::Client> = OnceLock::new();

async fn client(s: &Services) -> Result<KnowledgeClient, KnowledgeProblem> {
    let accounts = &s.accounts;
    let account = accounts.active_id().ok_or(KnowledgeProblem::SignedOut)?;
    let url = accounts
        .snapshot()
        .active_account()
        .map(|a| a.url.clone())
        .ok_or(KnowledgeProblem::SignedOut)?;
    let jwt = accounts
        .credentials(&account)
        .jwt(Freshness::ValidFor(TOKEN_MARGIN))
        .await
        .map_err(|_expired| KnowledgeProblem::SignedOut)?;
    let http = HTTP.get_or_init(reqwest::Client::new).clone();
    KnowledgeClient::new(&url, SessionToken::new(jwt.expose()), http)
        .map_err(|e| KnowledgeProblem::from(&e))
}

// Why: progress posted when it moves a whole percent, or every slice when the
// size is not known, so a large file does not flood the window.
fn stream(
    link: &'static ServiceLink,
    ticket: u64,
    asset: KnowledgeAssetId,
    name: String,
    cancel: Arc<AtomicBool>,
) {
    link.runtime.spawn(async move {
        let Some(folder) = dirs::download_dir() else {
            let result = Err(StreamStop::Unwritable);
            link.post(Event::Knowledge(KnowledgeEvent::Streamed {
                ticket,
                result,
            }));
            return;
        };
        let to = kept_path(&folder, &name);
        let result = match client(&link.services).await {
            Ok(api) => {
                let mut shown = None;
                let report = |received: u64, total: Option<u64>| {
                    let step = total
                        .filter(|t| *t > 0)
                        .map(|t| received.saturating_mul(100) / t);
                    if step.is_none() || step != shown {
                        shown = step;
                        let heard = KnowledgeEvent::Progress {
                            ticket,
                            received,
                            total,
                        };
                        link.post(Event::Knowledge(heard));
                    }
                };
                stream_into(&api, &asset, &to, &cancel, report)
                    .await
                    .map(|_| to)
            },
            Err(problem) => Err(StreamStop::Problem(problem)),
        };
        if let Ok(path) = &result
            && let Err(error) = open::that_detached(path)
        {
            tracing::warn!(%error, "a kept knowledge file could not be opened");
        }
        link.post(Event::Knowledge(KnowledgeEvent::Streamed {
            ticket,
            result,
        }));
    });
}

pub fn run(link: &'static ServiceLink, effect: KnowledgeEffect) {
    match effect {
        KnowledgeEffect::Call(call_) => {
            link.runtime.spawn(async move {
                let made = client(&link.services).await;
                let reach: KnowledgeLine<'_> = match &made {
                    Ok(client) => Ok(client),
                    Err(problem) => Err(*problem),
                };
                let heard = carry(reach, call_).await;
                link.post(Event::Knowledge(heard));
            });
        },
        KnowledgeEffect::ChooseFiles => link.handle.update(|_: &mut LiveApp, tx: &mut Tx| {
            tx.open_files(
                FileDialogOptions::default(),
                |app: &mut LiveApp, result, _: &mut Tx| {
                    let paths = result.ok().flatten().unwrap_or_default();
                    app.on(Event::Knowledge(KnowledgeEvent::FilesChosen(paths)));
                    settle(app);
                },
            );
        }),
        KnowledgeEffect::Stream {
            ticket,
            asset,
            name,
            cancel,
        } => stream(link, ticket, asset, name, cancel),
        KnowledgeEffect::Follow { round, after } => {
            link.runtime.spawn(async move {
                tokio::time::sleep(after).await;
                link.post(Event::Knowledge(KnowledgeEvent::FollowDue(round)));
            });
        },
    }
}
