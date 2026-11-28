//! Why the gate opened: an instance's refusal of the stored credential.
//!
//! The sync keeps a refusal as its status until a later attempt ends with
//! another outcome, so the gate reads it straight from the sync. A refusal is
//! answered, and no longer shown, once an account signs in or another account
//! signs out by hand. Step 1 shows the reason and, unless the user has begun
//! or a link named another instance, checks the instance that refused.

use gpui_kit::Context;
use systemprompt_harness::sync::SyncEngine;

use super::flow::{Event, Step};
use super::{SignInGate, address};
use crate::app::runtime;

impl SignInGate {
    pub(super) fn watch_sync(&mut self, cx: &Context<Self>) {
        let Some(engine) = self.services.handles().get::<SyncEngine>() else {
            return;
        };
        let feed = engine.subscribe();
        self.sync = Some(feed.borrow().clone());
        self.sync_feed = Some(runtime::pump(
            cx,
            feed,
            |this: &mut Self, status, cx| {
                this.sync = Some(status);
                this.offer_reason(cx);
            },
            |_, _, _| {},
        ));
    }

    pub(super) fn note_sign_ins(&mut self, cx: &Context<Self>) {
        let now = address::signed_in(&self.app.read(cx).accounts);
        if let Some(status) = &self.sync
            && address::answers_refusal(&self.signed_in, &now, status)
        {
            self.answered = Some(status.clone());
        }
        self.signed_in = now;
    }

    pub(super) fn offer_reason(&mut self, cx: &mut Context<Self>) {
        if !self.engaged || self.flow.step != Step::Connect || self.sync == self.answered {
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
