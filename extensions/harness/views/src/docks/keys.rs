//! The keys a dock answers to: Enter and Esc through the list bindings, A and R
//! as plain keys, and the feedback field. What each key means is decided in
//! [`super::dock_model::dock_action`].

use super::DocksView;
use super::dock_model::{DockAction, DockHead, DockKey, dock_action};
use gpui_kit::{Context, KeyDownEvent, Window};
use systemprompt_engine::run::Reply;

impl DocksView {
    pub(super) fn primary(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.press(DockKey::Activate, window, cx);
    }

    pub(super) fn secondary(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.press(DockKey::Dismiss, window, cx);
    }

    fn press(&mut self, key: DockKey<'_>, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let head = self.head(cx).map(|(head, _)| head);
        let typing = self.typing(window, cx);
        let action = dock_action(head.as_ref().map(DockHead::kind), key, typing, self.armed());
        let (Some(action), Some(head)) = (action, head) else {
            return false;
        };
        match (action, head) {
            (DockAction::AllowOnce, DockHead::Permission(ask)) => {
                self.reply(&ask.id, Reply::Once, cx);
            },
            (DockAction::AllowAlways, DockHead::Permission(ask)) => {
                self.reply(&ask.id, Reply::Always, cx);
            },
            (DockAction::Reject, DockHead::Permission(ask)) => {
                self.reply(&ask.id, Reply::Reject { feedback: None }, cx);
            },
            (DockAction::StartRejecting, DockHead::Permission(_)) => {
                self.start_rejecting(window, cx);
            },
            (DockAction::SubmitQuestion, DockHead::Question(ask)) => {
                self.submit_question(&ask, cx);
            },
            (DockAction::DismissQuestion, DockHead::Question(ask)) => {
                self.dismiss_question(&ask.id, cx);
            },
            _ => return false,
        }
        true
    }

    pub(super) fn field_submitted(&self, cx: &mut Context<Self>) {
        match self.head(cx).map(|(head, _)| head) {
            Some(DockHead::Permission(ask)) if self.rejecting => {
                self.reject_with_feedback(&ask.id, cx);
            },
            Some(DockHead::Question(ask)) => self.submit_question(&ask, cx),
            _ => {},
        }
    }

    pub(super) fn field_escaped(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.rejecting = false;
        self.focus.focus(window, cx);
        cx.notify();
    }

    pub(super) fn on_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let modifiers = &event.keystroke.modifiers;
        let modified = modifiers.control || modifiers.alt || modifiers.platform || modifiers.shift;
        let key = DockKey::Plain {
            key: event.keystroke.key.as_str(),
            modified,
        };
        if self.press(key, window, cx) {
            cx.stop_propagation();
        }
    }
}
