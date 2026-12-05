//! What the desktop knows when it answers a phone's first message: the
//! pairing shown, the tokens already used, the paired phones and the
//! sessions a phone may resume.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use systemprompt_remote::keys::PublicKey;
use systemprompt_remote::pairing::{PairingToken, ShownPairing};
use systemprompt_remote::session::AcceptPolicy;
use systemprompt_remote::{RemoteProtocol, RemoteSessionId};

use super::shared::now_ms;
use super::tunnel::LineCtx;

pub(super) struct TunnelPolicy<'a> {
    pub(super) ctx: &'a LineCtx,
}

impl AcceptPolicy for TunnelPolicy<'_> {
    fn protocol(&self) -> &RemoteProtocol {
        &self.ctx.protocol
    }

    fn pairing(&self) -> Option<ShownPairing> {
        self.ctx.shared.shown().map(|pairing| pairing.shown())
    }

    fn used(&self, token: &PairingToken) -> bool {
        self.ctx
            .shared
            .ledger
            .get()
            .is_none_or(|ledger| ledger.used(token, now_ms()))
    }

    fn claim(&self, token: &PairingToken) -> bool {
        let (Some(ledger), Some(shown)) = (self.ctx.shared.ledger.get(), self.pairing()) else {
            return false;
        };
        ledger
            .claim(token, shown.expires, now_ms())
            .unwrap_or_else(|error| {
                tracing::warn!(%error, "a pairing token could not be marked used; refused");
                false
            })
    }

    fn device(&self, phone: &PublicKey) -> bool {
        self.ctx
            .shared
            .ledger
            .get()
            .is_some_and(|ledger| ledger.knows(&self.ctx.account, phone))
    }

    fn session(&self, id: &RemoteSessionId, phone: &PublicKey) -> Option<u32> {
        self.ctx.shared.book.session(id, phone)
    }

    fn now(&self) -> u64 {
        now_ms()
    }
}
