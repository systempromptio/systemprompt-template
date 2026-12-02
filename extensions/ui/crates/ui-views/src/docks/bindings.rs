//! Every dock intent on a key or in the command palette, in the table shape
//! the transcript's uses, written in the kit's platform notation. The held
//! request answers on plain keys while the dock has focus: Enter gives the
//! primary answer (Allow once, Confirm, Answer, Restore, Retry), A always
//! allows (then Enter confirms), D denies, R denies with a reason, [ and ]
//! step through the queue and E shows more or less. Escape backs out of a
//! stage, or lowers the request; it never denies. A held key's repeats
//! never decide, and while words are being written the letters are the
//! field's.

use super::request_notice::NoticeKind;
use super::{DockIntent, strings};
use crate::transcript::{Binding, IntoMake, Make, chord, palette};

impl IntoMake<Self> for DockIntent {
    fn into_make(self) -> Make<Self> {
        Make::Plain(self)
    }
}

pub(crate) const APPROVE_KEYS: &str = "Enter";
pub(crate) const DENY_KEYS: &str = "D";
pub(crate) const ALWAYS_KEYS: &str = "A";
pub(crate) const REASON_KEYS: &str = "R";
pub(crate) const PREVIOUS_KEYS: &str = "[";
pub(crate) const NEXT_KEYS: &str = "]";
pub(crate) const EXPAND_KEYS: &str = "E";

const OFFLINE: NoticeKind = NoticeKind::Offline;
const SEND_FAILED: NoticeKind = NoticeKind::SendFailed;

#[must_use]
pub fn dock_bindings() -> Vec<Binding<DockIntent>> {
    vec![
        chord(DockIntent::Approve, APPROVE_KEYS),
        chord(DockIntent::deny, DENY_KEYS),
        chord(DockIntent::Widen, ALWAYS_KEYS),
        chord(DockIntent::ConfirmWiden, APPROVE_KEYS),
        chord(DockIntent::CancelWiden, "Escape"),
        chord(DockIntent::OpenReason, REASON_KEYS),
        chord(DockIntent::CancelReason, "Escape"),
        chord(DockIntent::ToggleOption, "1"),
        chord(DockIntent::Answer, "Enter"),
        chord(DockIntent::Restore, "Enter"),
        chord(DockIntent::Previous, PREVIOUS_KEYS),
        chord(DockIntent::Next, NEXT_KEYS),
        chord(DockIntent::ToggleExpand, EXPAND_KEYS),
        chord(DockIntent::Collapse, "Escape"),
        chord(DockIntent::FocusDock, "Mod+Shift+A"),
        palette(DockIntent::Dismiss, strings::SKIP_PALETTE),
        palette(DockIntent::BringForward, strings::BRING_FORWARD),
        palette(DockIntent::Collapse, strings::HIDE),
        palette(DockIntent::Expand, strings::UNHIDE),
        palette(DockIntent::FocusDock, strings::FOCUS),
        palette(DockIntent::Approve, strings::APPROVE_HEAD),
        palette(DockIntent::deny, strings::DENY_HEAD),
        palette(DockIntent::Widen, strings::WIDEN_PALETTE),
        palette(DockIntent::OpenReason, strings::REASON_PALETTE),
        palette(DockIntent::Restore, strings::RESTORE_PALETTE),
        palette(DockIntent::Retry(OFFLINE), strings::RETRY_CONNECTION),
        palette(DockIntent::Retry(SEND_FAILED), strings::RETRY_SEND),
        palette(DockIntent::SignIn, strings::SIGN_IN_PALETTE),
        palette(DockIntent::EditDraft, strings::EDIT_DRAFT_PALETTE),
        palette(DockIntent::DiscardDraft, strings::DISCARD_DRAFT),
        palette(DockIntent::ToggleExpand, strings::TOGGLE_EXPAND),
    ]
}
