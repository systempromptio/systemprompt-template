//! Every update intent in the command palette, in the table shape the
//! transcript's uses.

use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::UpdateFlowIntent;
use super::words::UpdateFlowWords as W;
use crate::transcript::{Binding, IntoMake, Make, palette};

impl IntoMake<Self> for UpdateFlowIntent {
    fn into_make(self) -> Make<Self> {
        Make::Plain(self)
    }
}

#[must_use]
pub fn update_flow_bindings_in(locale: Locale) -> Vec<Binding<UpdateFlowIntent>> {
    let say = |key: W| key.text(locale);
    vec![
        palette(UpdateFlowIntent::Open, say(W::CmdOpen)),
        palette(UpdateFlowIntent::Later, say(W::CmdLater)),
        palette(UpdateFlowIntent::Tonight, say(W::CmdTonight)),
        palette(UpdateFlowIntent::OnQuit, say(W::CmdOnQuit)),
        palette(UpdateFlowIntent::RestartNow, say(W::CmdRestart)),
        palette(UpdateFlowIntent::Retry, say(W::CmdRetry)),
        palette(UpdateFlowIntent::Check, say(W::AboutCheck)),
        palette(UpdateFlowIntent::DownloadPage, say(W::CmdDownload)),
        palette(UpdateFlowIntent::ToggleKeepRunning, say(W::CmdToggleKeep)),
        palette(UpdateFlowIntent::KeepRunning, say(W::CmdKeep)),
        palette(UpdateFlowIntent::QuitInstead, say(W::CmdQuit)),
        palette(UpdateFlowIntent::Support, say(W::CmdSupport)),
    ]
}
