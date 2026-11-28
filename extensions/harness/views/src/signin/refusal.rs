//! Why the gate opened: an instance's refusal of the stored credential.
//!
//! The refusal comes from `crate::app::refusals`, which keeps it after the
//! sync goes idle; the gate forgets it once that account is signed in again.
//! Step 1 shows the reason and, unless the user has begun or a link named
//! another instance, checks the instance that refused.

use gpui_kit::Context;
use systemprompt_device::view::{AccountStatus, SyncStatus};

use super::flow::{Event, Step};
use super::{SignInGate, address};
use crate::app::refusals::Refusals;
use crate::app::runtime;

impl SignInGate {
    pub(super) fn watch_refusals(&mut self, cx: &Context<Self>) {
        let Some(refusals) = self.services.handles().get::<Refusals>() else {
            return;
        };
        let feed = refusals.subscribe();
        self.sync.clone_from(&feed.borrow());
        self.refusal_feed = Some(runtime::pump(
            cx,
            feed,
            |this: &mut Self, refusal, cx| {
                this.sync = refusal;
                this.forget_answered_refusal(cx);
                this.offer_reason(cx);
            },
            |_, _, _| {},
        ));
    }

    pub(super) fn forget_answered_refusal(&mut self, cx: &Context<Self>) {
        let answered = match &self.sync {
            Some(SyncStatus::Error { account, .. }) => self
                .app
                .read(cx)
                .accounts
                .account(account)
                .is_none_or(|view| view.status == AccountStatus::SignedIn),
            _ => false,
        };
        if answered {
            self.sync = None;
        }
    }

    pub(super) fn offer_reason(&mut self, cx: &mut Context<Self>) {
        if !self.engaged || self.flow.step != Step::Connect {
            return;
        }
        let Some(found) = self
            .sync
            .as_ref()
            .and_then(|status| address::signed_out_reason(&self.app.read(cx).accounts, status))
        else {
            return;
        };
        if self.flow.signed_out == Some(found.reason) {
            return;
        }
        if self.flow.untouched() && self.named.is_none() && self.flow.address != found.url {
            let secure = self.flow.secure;
            self.engage(&found.url, secure, cx);
            return;
        }
        self.apply(Event::SignedOut(found.reason), cx);
    }
}
