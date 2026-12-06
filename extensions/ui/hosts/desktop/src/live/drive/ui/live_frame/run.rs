//! The live page's seam calls carried out on the tokio side, over a seam
//! built from the signed-in account, each answer posted back to the window.

use std::time::Duration;

use systemprompt_device::client::Freshness;
use systemprompt_drive::client::ContentFormat;
use systemprompt_identifiers::DocumentId;
use url::Url;

use super::super::super::super::Event;
use super::super::super::super::runner::ServiceLink;
use super::super::super::super::services::Services;
use super::super::DriveUiEvent;
use super::http::HttpLiveSeam;
use super::seam::{LiveProblem, carry};
use super::{LiveCall, LiveHeard};

const TOKEN_MARGIN: Duration = Duration::from_secs(60);

async fn seam(s: &Services) -> Result<HttpLiveSeam, LiveProblem> {
    let accounts = &s.accounts;
    let account = accounts.active_id().ok_or(LiveProblem::SignedOut)?;
    let url = accounts
        .snapshot()
        .active_account()
        .map(|a| a.url.clone())
        .ok_or(LiveProblem::SignedOut)?;
    let jwt = accounts
        .credentials(&account)
        .jwt(Freshness::ValidFor(TOKEN_MARGIN))
        .await
        .map_err(|_expired| LiveProblem::SignedOut)?;
    let mut base = Url::parse(&url).map_err(|_bad| LiveProblem::Failed)?;
    if !base.path().ends_with('/') {
        let path = format!("{}/", base.path());
        base.set_path(&path);
    }
    Ok(HttpLiveSeam {
        base,
        token: jwt.expose().to_owned(),
        http: s.http.reqwest().clone(),
    })
}

fn failed(call: LiveCall, problem: LiveProblem) -> LiveHeard {
    match call {
        LiveCall::Permissions(document) => LiveHeard::Permissions {
            document,
            result: Err(problem),
        },
        LiveCall::Decide { document, .. } | LiveCall::Revoke { document, .. } => {
            LiveHeard::Decided {
                document,
                result: Err(problem),
            }
        },
        LiveCall::Call {
            document, frame, ..
        } => LiveHeard::Called {
            document,
            frame,
            result: Err(problem),
        },
        LiveCall::Source(document) => LiveHeard::Source {
            document,
            result: Err(problem),
        },
        LiveCall::Approve {
            document, frame, ..
        } => LiveHeard::Approved {
            document,
            frame,
            result: Err(problem),
        },
        LiveCall::Publish { document, id, .. } => LiveHeard::Published {
            document,
            id,
            result: Err(problem),
        },
    }
}

async fn source(s: &Services, document: &DocumentId) -> Result<String, LiveProblem> {
    let client = s
        .person
        .client(&s.drive)
        .map_err(|_signed_out| LiveProblem::SignedOut)?;
    let read = client
        .content(document, ContentFormat::Stored, None)
        .await
        .map_err(|_unread| LiveProblem::Offline)?;
    String::from_utf8(read.bytes).map_err(|_not_text| LiveProblem::Failed)
}

pub(crate) fn run(link: &'static ServiceLink, call: LiveCall) {
    link.spawn_task("live page call", async move {
        if let LiveCall::Source(document) = &call {
            let result = source(&link.services, document).await;
            let document = document.clone();
            link.post(Event::DriveUi(DriveUiEvent::Live(LiveHeard::Source {
                document,
                result,
            })));
            return;
        }
        let heard = match seam(&link.services).await {
            Ok(seam) => carry(&seam, call).await,
            Err(problem) => failed(call, problem),
        };
        link.post(Event::DriveUi(DriveUiEvent::Live(heard)));
    });
}
