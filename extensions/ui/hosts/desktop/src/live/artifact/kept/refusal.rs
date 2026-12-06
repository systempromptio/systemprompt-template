//! A broker refusal as the artifact section words it.

use systemprompt_models::documents::live_pages::LivePageCode;
use systemprompt_ui_sections::artifact::LiveRefusal;

use super::broker::Refusal;

#[must_use]
pub(crate) const fn code(code: LivePageCode) -> LiveRefusal {
    match code {
        LivePageCode::Reauth => LiveRefusal::Reauth,
        LivePageCode::NeedsReauth => LiveRefusal::NeedsReauth,
        LivePageCode::ServerNotConnected => LiveRefusal::NotConnected,
        LivePageCode::BlockedByPolicy => LiveRefusal::BlockedByPolicy,
        LivePageCode::ApprovalRequired => LiveRefusal::ApprovalRequired,
        LivePageCode::ToolError => LiveRefusal::ToolError,
        LivePageCode::ServerUnavailable => LiveRefusal::Unavailable,
        LivePageCode::NotInManifest => LiveRefusal::NotInManifest,
        LivePageCode::NotDeclared => LiveRefusal::NotDeclared,
        LivePageCode::NotWriter => LiveRefusal::NotWriter,
        LivePageCode::Conflict => LiveRefusal::Conflict,
        LivePageCode::TooLarge => LiveRefusal::TooLarge,
        LivePageCode::InvalidContent | LivePageCode::BadRequest => LiveRefusal::Invalid,
        LivePageCode::NotFound | LivePageCode::Internal => LiveRefusal::Failed,
    }
}

#[must_use]
pub(crate) const fn of(refusal: Refusal) -> LiveRefusal {
    match refusal {
        Refusal::Code(c) => code(c),
        Refusal::Offline => LiveRefusal::Offline,
        Refusal::Failed => LiveRefusal::Failed,
        Refusal::Withheld => LiveRefusal::Withheld,
        Refusal::ToolError => LiveRefusal::ToolError,
        Refusal::NoContext => LiveRefusal::NoContext,
    }
}
