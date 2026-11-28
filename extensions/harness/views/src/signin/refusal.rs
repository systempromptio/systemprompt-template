//! Why the gate opened: the active instance's refusal of the stored
//! credential, read from the sync status and shown on step 1.

use gpui_kit::Context;
use systemprompt_device::view::SyncStatus;

use super::flow::{Event, Step};
use super::{SignInGate, address};

impl SignInGate {
    pub(super) fn on_sync(&mut self, status: SyncStatus, cx: &mut Context<Self>) {
        self.sync = Some(status);
        self.offer_reason(cx);
    }

    pub(super) fn offer_reason(&mut self, cx: &mut Context<Self>) {
        if !self.engaged || self.flow.step != Step::Connect {
            return;
        }
        let reason = self
            .sync
            .as_ref()
            .and_then(|status| address::signed_out_reason(&self.app.read(cx).accounts, status));
        if let Some(reason) = reason.filter(|reason| self.flow.signed_out != Some(*reason)) {
            self.apply(Event::SignedOut(reason), cx);
        }
    }
}
