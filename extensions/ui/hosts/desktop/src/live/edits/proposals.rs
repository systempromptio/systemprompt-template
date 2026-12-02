//! What the working pane does when a proposal it showed is no longer open.
//!
//! The person settled it in the browser, where their own session may review
//! it. An accepted one reloads the document's body to the landed revision
//! and raises a toast saying the edit landed; a rejected one raises a toast
//! saying it was declined. One whose outcome the read does not carry still
//! reloads the body, with no toast.

use std::time::{SystemTime, UNIX_EPOCH};

use systemprompt_identifiers::DocumentProposalId;
use systemprompt_models::documents::client::DriveProposalDetail;
use systemprompt_ui_views::components::feedback::Tone;
use systemprompt_ui_views::components::toast::ToastSpec;
use systemprompt_ui_views::drive::{PROPOSAL_DECLINED, PROPOSAL_LANDED};

use super::super::LiveApp;
use super::super::work::reduce::{reload_preview, title_of};

pub const OPEN: &str = "open";
pub const ACCEPTED: &str = "accepted";
pub const REJECTED: &str = "rejected";

fn now_s() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64())
}

fn toast(app: &mut LiveApp, tone: Tone, title: &str, document: &str) {
    let spec = ToastSpec::new(tone, title).description(title_of(app, document));
    app.toast_at(spec, None, now_s());
}

// Why: `gone` are the cards drawn before this read and missing from its open
// proposals; `closed` are the read's settled proposals, which name how each
// one ended.
pub fn settle(
    app: &mut LiveApp,
    document: &str,
    gone: &[DocumentProposalId],
    closed: &[DriveProposalDetail],
) {
    let (mut landed, mut declined, mut unknown) = (false, false, false);
    for id in gone {
        let status = closed
            .iter()
            .find(|d| d.proposal.id == *id)
            .map(|d| d.proposal.status.as_str());
        match status {
            Some(ACCEPTED) => landed = true,
            Some(REJECTED) => declined = true,
            _ => unknown = true,
        }
    }
    if landed || unknown {
        reload_preview(app, document);
    }
    if landed {
        toast(app, Tone::Success, PROPOSAL_LANDED, document);
    }
    if declined {
        toast(app, Tone::Neutral, PROPOSAL_DECLINED, document);
    }
}
