//! The manifest signing key's review.
//!
//! Nothing is trusted on first use: the sync applies no instance whose key the
//! person has not trusted, so the first key an instance offers is put to them
//! on the gate at once, with its address and fingerprint, to trust or cancel
//! (which signs out). A changed key waits behind the title bar's review
//! control, which opens the same step with the trusted and the offered
//! fingerprints side by side. Only the fingerprint shown is ever pinned.

use systemprompt_device::accounts::AccountsSnapshot;
use systemprompt_device::protocol::ids::AccountId;
use systemprompt_device::view::KeyOffer;
use systemprompt_ui_views::signin::{SignInStage, SyncHold};

use super::error::LiveError;
use super::{Effect, Gate, LiveApp};

#[must_use]
pub fn pending(accounts: &AccountsSnapshot) -> Option<(&AccountId, &KeyOffer)> {
    let active = accounts.active.as_ref()?;
    if accounts.needs_sign_in() {
        return None;
    }
    accounts
        .offers
        .iter()
        .find(|o| &o.account == active)
        .map(|o| (&o.account, &o.offer))
}

#[must_use]
pub fn review(accounts: &AccountsSnapshot) -> Option<SignInStage> {
    let (account, offer) = pending(accounts)?;
    Some(SignInStage::KeyTrust {
        instance: address(accounts, account),
        offered: offer.offered.to_string(),
        pinned: offer.pinned.as_ref().map(ToString::to_string),
    })
}

fn address(accounts: &AccountsSnapshot, account: &AccountId) -> String {
    accounts
        .account(account)
        .map_or_else(String::new, |a| a.url.clone())
}

const fn reviewing(gate: Option<&Gate>) -> bool {
    matches!(
        gate,
        Some(Gate {
            stage: SignInStage::KeyTrust { .. },
            ..
        })
    )
}

impl LiveApp {
    #[must_use]
    pub fn key_awaits_review(&self) -> bool {
        pending(&self.accounts).is_some()
    }

    // Why: a review whose key was trusted, or whose account signed out,
    // has nothing left to ask; the gate then follows the accounts as usual.
    pub(super) fn close_settled_review(&mut self) {
        if reviewing(self.gate.as_ref()) && !self.key_awaits_review() {
            self.gate = None;
        }
    }

    // Why: an open review follows the key on offer; a first key opens the
    // review over the window, while a changed one waits for the title bar's
    // control so the window says what changed before it asks.
    pub(super) fn follow_key_offer(&mut self) {
        let Some(stage) = review(&self.accounts) else {
            return;
        };
        let first = matches!(stage, SignInStage::KeyTrust { pinned: None, .. });
        if reviewing(self.gate.as_ref()) || (first && self.gate.is_none()) {
            self.gate = Some(Gate::at(stage));
        }
    }

    pub(super) fn review_key(&mut self) {
        if let Some(stage) = review(&self.accounts) {
            self.gate = Some(Gate::at(stage));
        }
    }

    pub(super) fn trust_key(&mut self) {
        if self.trusting {
            return;
        }
        let Some((account, offer)) = pending(&self.accounts) else {
            return;
        };
        let (account, key) = (account.clone(), offer.offered.clone());
        self.trusting = true;
        self.push(Effect::Trust { account, key });
    }

    // Why: a key that could not be kept is said on the gate with Retry,
    // which asks again from the review.
    pub(super) fn key_trusted(&mut self, result: Result<(), LiveError>) {
        self.trusting = false;
        match result {
            Ok(()) => self.retry_sync(),
            Err(cause) => {
                tracing::warn!(%cause, "trusting the instance's signing key failed");
                let instance = self
                    .accounts
                    .active
                    .as_ref()
                    .map_or_else(String::new, |id| address(&self.accounts, id));
                if let Some(gate) = self
                    .gate
                    .as_mut()
                    .filter(|g| matches!(g.stage, SignInStage::KeyTrust { .. }))
                {
                    gate.stage = SignInStage::Sync {
                        instance,
                        hold: SyncHold::PinUnwritable,
                    };
                }
            },
        }
    }
}
