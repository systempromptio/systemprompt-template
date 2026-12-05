//! The remote pages inside the phone.
//!
//! The host trait over [`PhoneState`], the drawer's way in, the poll that
//! carries the pages' intents to the remote join and its updates back, a
//! scanned code, and the keys.

use std::mem::take;

use systemprompt_ui_components::theme::rune::{Key, KeyEvent, TextEdit};
use systemprompt_ui_views::transcript::Reach;

use super::PhoneState;
use super::remote::{PhoneRemoteHost, PhoneRemoteIntent, PhoneRemoteState, RemoteScreen};
use crate::live::RemoteJoin;
use crate::route::Screen;
use crate::view::remote::{RemoteKeyIntent, remote_bindings};

impl PhoneRemoteHost for PhoneState {
    const CHROME: bool = true;

    fn remote(&mut self) -> &mut PhoneRemoteState {
        &mut self.remote
    }
}

// Why: a chord of the remote table ("Escape", "Mod+R", "Mod+Enter",
// "Mod+.") against the key the host sent.
fn pressed(keys: &str, key: &KeyEvent) -> bool {
    match keys.strip_prefix("Mod+") {
        None => keys == "Escape" && key.key == Key::Escape,
        Some("Enter") => key.key == Key::Enter && key.mods.cmd,
        Some(rest) => {
            let mut chars = rest.chars();
            matches!((chars.next(), chars.next()), (Some(c), None) if key.is_command(c))
        },
    }
}

impl PhoneState {
    // Why: a phone whose remote pages drive `join` (a host without a
    // client, or a test over a scripted desktop).
    #[must_use]
    pub fn with_remote(mut self, join: RemoteJoin) -> Self {
        self.remote_join = Some(join);
        self
    }

    // Why: the drawer's entry: the remote pages as a root, listing the
    // paired desktop again.
    pub fn open_remote(&mut self) {
        self.routes.reset(Screen::Remote);
        self.drawer.close();
        self.remote.reload();
    }

    // Why: the scan's answer (a code, a refusal, a scanner closed) is the
    // remote pairing's while its page is open, and the sign-in's otherwise.
    pub(super) fn remote_pairing(&self) -> bool {
        *self.routes.top() == Screen::Remote && self.remote.screen == RemoteScreen::Pair
    }

    // Why: the code comes back when the remote pairing does not take it.
    pub(super) fn remote_scanned(&mut self, code: String) -> Option<String> {
        if !self.remote_pairing() {
            return Some(code);
        }
        self.remote.code = TextEdit::new(code);
        self.remote.read_code();
        None
    }

    // Why: the language and clock in step with the phone's, the join's
    // updates into the pages, and the pages' intents to the join. A scan
    // goes to the device's camera seam, answered through
    // [`PhoneState::pairing_scanned`]. With no join the intents stay queued.
    pub fn poll_remote(&mut self) -> bool {
        self.remote.locale = self.locale;
        self.remote.now = self.now;
        let mut changed = false;
        if let Some(join) = &self.remote_join {
            for update in join.drain() {
                crate::bind::remote::apply(&mut self.remote, update);
                changed = true;
            }
        }
        let Some(join) = self.remote_join.clone() else {
            return changed;
        };
        if self.remote.outbox.is_empty() {
            return changed;
        }
        self.remote.fault = None;
        for intent in take(&mut self.remote.outbox) {
            if intent == PhoneRemoteIntent::Scan {
                self.platform.request_pairing_scan();
            } else {
                join.act(intent);
            }
        }
        true
    }

    // Why: the remote table's chords while its pages are open; Escape on the
    // desktops list is left to the shell, which opens the drawer.
    pub fn remote_key(&mut self, key: &KeyEvent) -> bool {
        if *self.routes.top() != Screen::Remote {
            return false;
        }
        for binding in remote_bindings(self.locale) {
            let Reach::Chord(keys) = binding.reach else {
                continue;
            };
            let Some(intent) = binding.intent(None) else {
                continue;
            };
            if !pressed(keys, key) {
                continue;
            }
            if intent == RemoteKeyIntent::Back && self.remote.screen == RemoteScreen::Desktops {
                return false;
            }
            self.remote.apply(intent);
            return true;
        }
        false
    }
}
