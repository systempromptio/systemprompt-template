//! Every cloud chat intent in the command palette, in the table shape the
//! transcript's uses.

use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::CloudChatIntent;
use super::words::CloudChatWords as W;
use crate::transcript::{Binding, IntoMake, Make, palette};

impl IntoMake<Self> for CloudChatIntent {
    fn into_make(self) -> Make<Self> {
        Make::Plain(self)
    }
}

#[must_use]
pub fn cloud_chat_bindings_in(locale: Locale) -> Vec<Binding<CloudChatIntent>> {
    let say = |key: W| key.text(locale);
    vec![
        palette(CloudChatIntent::Back, say(W::CmdBack)),
        palette(CloudChatIntent::Send, say(W::CmdSend)),
        palette(CloudChatIntent::Withdraw, say(W::CmdWithdraw)),
        palette(CloudChatIntent::Retry, say(W::CmdRetry)),
    ]
}
