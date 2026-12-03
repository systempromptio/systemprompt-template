//! Every remote control action on a key or in the command palette, in the
//! table shape the transcript's uses, and what each does to the state.

use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_views::transcript::{Binding, IntoMake, Make, chord, palette};

use super::words::PhoneRemoteWords as W;
use crate::state::remote::PhoneRemoteState;

/// An action of the remote pages reached without a pointer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RemoteKeyIntent {
    Back,
    PairDesktop,
    Scan,
    Retry,
    Send,
    Stop,
    Answer,
    Approve,
    Deny,
}

impl IntoMake<Self> for RemoteKeyIntent {
    fn into_make(self) -> Make<Self> {
        Make::Plain(self)
    }
}

#[must_use]
pub fn remote_bindings(locale: Locale) -> Vec<Binding<RemoteKeyIntent>> {
    vec![
        chord(RemoteKeyIntent::Back, "Escape"),
        palette(RemoteKeyIntent::PairDesktop, W::PairTitle.text(locale)),
        palette(RemoteKeyIntent::Scan, W::Scan.text(locale)),
        chord(RemoteKeyIntent::Retry, "Mod+R"),
        chord(RemoteKeyIntent::Send, "Mod+Enter"),
        chord(RemoteKeyIntent::Stop, "Mod+."),
        palette(RemoteKeyIntent::Answer, W::Answer.text(locale)),
        palette(RemoteKeyIntent::Approve, W::Approve.text(locale)),
        palette(RemoteKeyIntent::Deny, W::Deny.text(locale)),
    ]
}

impl PhoneRemoteState {
    // Why: a key decides the oldest permission waiting, as the pages list it.
    pub fn apply(&mut self, intent: RemoteKeyIntent) {
        let oldest = self
            .session
            .as_ref()
            .and_then(|s| s.permissions.first())
            .map(|p| p.id.clone());
        match intent {
            RemoteKeyIntent::Back => self.back(),
            RemoteKeyIntent::PairDesktop => self.start_pairing(),
            RemoteKeyIntent::Scan => self.scan(),
            RemoteKeyIntent::Retry => self.reload(),
            RemoteKeyIntent::Send => self.prompt(),
            RemoteKeyIntent::Stop => self.stop(),
            RemoteKeyIntent::Answer => self.answer(),
            RemoteKeyIntent::Approve => {
                if let Some(id) = oldest {
                    self.decide(id, true);
                }
            },
            RemoteKeyIntent::Deny => {
                if let Some(id) = oldest {
                    self.decide(id, false);
                }
            },
        }
    }
}
