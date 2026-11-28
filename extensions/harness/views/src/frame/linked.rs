//! Hands what a link asked for to the view that can show it: a picker to the
//! composer, a revert confirmation to the session's transcript. A request
//! waits while the gate is up or until the view has what it needs.

use gpui_kit::{Context, Window};

use super::Frame;
use crate::state::linked::LinkedControl;

impl Frame {
    pub(super) fn offer_linked_control(&self, window: &mut Window, cx: &mut Context<Self>) {
        let (control, signed_out) = {
            let state = self.app.read(cx);
            (state.linked.control().cloned(), state.needs_sign_in())
        };
        let Some(control) = control.filter(|_| !signed_out) else {
            return;
        };
        self.composer
            .update(cx, |composer, cx| composer.close_pickers(window, cx));
        let taken = match &control {
            LinkedControl::Picker(picker) => self
                .composer
                .update(cx, |composer, cx| composer.open_picker(*picker, window, cx)),
            LinkedControl::Revert { session, prompt } => self
                .panes
                .iter()
                .find(|pane| &pane.id == session)
                .is_some_and(|pane| {
                    pane.transcript.update(cx, |transcript, cx| {
                        transcript.confirm_linked_revert(*prompt, window, cx)
                    })
                }),
        };
        if taken {
            self.app.update(cx, |app, _| app.linked.take_control());
        }
    }
}
