//! The live page's seam calls carried out on the tokio side, over a seam
//! built from the signed-in account, each answer posted back to the window.

use std::sync::OnceLock;
use std::time::Duration;

use systemprompt_device::client::Freshness;
use url::Url;

use super::super::super::super::Event;
use super::super::super::super::runner::ServiceLink;
use super::super::super::super::services::Services;
use super::super::DriveUiEvent;
use super::http::HttpLiveSeam;
use super::seam::{LiveProblem, carry};
use super::{LiveCall, LiveHeard};

const TOKEN_MARGIN: Duration = Duration::from_secs(60);

static HTTP: OnceLock<reqwest::Client> = OnceLock::new();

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
        http: HTTP.get_or_init(reqwest::Client::new).clone(),
    })
}

fn failed(call: LiveCall, problem: LiveProblem) -> LiveHeard {
    match call {
        LiveCall::Permissions(document) => LiveHeard::Permissions {
            document,
            result: Err(problem),
        },
        LiveCall::Decide { document, .. } => LiveHeard::Decided {
            document,
            result: Err(problem),
        },
        LiveCall::Call {
            document, frame, ..
        } => LiveHeard::Called {
            document,
            frame,
            result: Err(problem),
        },
    }
}

pub(crate) fn run(link: &'static ServiceLink, call: LiveCall) {
    link.runtime.spawn(async move {
        let heard = match seam(&link.services).await {
            Ok(seam) => carry(&seam, call).await,
            Err(problem) => failed(call, problem),
        };
        link.post(Event::DriveUi(DriveUiEvent::Live(heard)));
    });
}
