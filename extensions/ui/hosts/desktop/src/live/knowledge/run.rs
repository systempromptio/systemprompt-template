//! The knowledge effects carried out on the tokio side: a call over a
//! client built for it from the signed-in account (its address and a
//! session token fresh for a minute, as the update feed's is), the system's
//! file dialog, and a downloaded file kept in the downloads folder.

use std::path::Path;
use std::sync::OnceLock;
use std::time::Duration;

use systemprompt_device::client::Freshness;
use systemprompt_identifiers::SessionToken;
use systemprompt_knowledge_entry::client::KnowledgeClient;
use systemprompt_ui_views::components::theme::rune::{FileDialogOptions, Tx};

use super::super::runner::{ServiceLink, settle};
use super::super::services::Services;
use super::super::{Event, LiveApp};
use super::effect::{KnowledgeEffect, KnowledgeEvent, KnowledgeProblem};
use super::service::{KnowledgeLine, carry};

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

fn keep(name: &str, bytes: &[u8]) {
    let Some(folder) = dirs::download_dir() else {
        tracing::warn!("no downloads folder to keep a knowledge file in");
        return;
    };
    // Why: the name the instance gave, never a path it could climb out by.
    let name = Path::new(name)
        .file_name()
        .map_or_else(|| "download".into(), |n| n.to_string_lossy().into_owned());
    let path = folder.join(name);
    if let Err(error) = std::fs::write(&path, bytes) {
        tracing::warn!(%error, "a knowledge file could not be kept");
        return;
    }
    if let Err(error) = open::that_detached(&path) {
        tracing::warn!(%error, "a kept knowledge file could not be opened");
    }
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
        KnowledgeEffect::Keep { name, bytes } => {
            link.runtime.spawn_blocking(move || keep(&name, &bytes));
        },
    }
}
