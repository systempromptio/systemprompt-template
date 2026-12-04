//! Every collab intent on a key or in the command palette.

use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::CollabIntent;
use super::words::CollabWords as W;
use crate::transcript::{Binding, IntoMake, Make, chord, palette};

impl IntoMake<Self> for CollabIntent {
    fn into_make(self) -> Make<Self> {
        Make::Plain(self)
    }
}

#[must_use]
pub fn collab_bindings(locale: Locale) -> Vec<Binding<CollabIntent>> {
    vec![
        chord(CollabIntent::RetryNow, "Mod+Alt+L"),
        palette(CollabIntent::RetryNow, W::CmdRetry.text(locale)),
        palette(CollabIntent::FollowPeer, W::CmdFollow.text(locale)),
        palette(CollabIntent::SignIn, W::CmdSignIn.text(locale)),
    ]
}
