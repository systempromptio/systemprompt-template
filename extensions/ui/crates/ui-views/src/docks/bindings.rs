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
use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::DockIntent;
use super::strings::DockWords as W;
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
    dock_bindings_in(Locale::En)
}

#[must_use]
pub fn dock_bindings_in(locale: Locale) -> Vec<Binding<DockIntent>> {
    let l = locale;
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
        palette(DockIntent::Dismiss, W::SkipPalette.text(l)),
        palette(DockIntent::BringForward, W::BringForward.text(l)),
        palette(DockIntent::Collapse, W::Hide.text(l)),
        palette(DockIntent::Expand, W::Unhide.text(l)),
        palette(DockIntent::FocusDock, W::Focus.text(l)),
        palette(DockIntent::Approve, W::ApproveHead.text(l)),
        palette(DockIntent::deny, W::DenyHead.text(l)),
        palette(DockIntent::Widen, W::WidenPalette.text(l)),
        palette(DockIntent::OpenReason, W::ReasonPalette.text(l)),
        palette(DockIntent::Restore, W::RestorePalette.text(l)),
        palette(DockIntent::Retry(OFFLINE), W::RetryConnection.text(l)),
        palette(DockIntent::Retry(SEND_FAILED), W::RetrySend.text(l)),
        palette(DockIntent::SignIn, W::SignInPalette.text(l)),
        palette(DockIntent::EditDraft, W::EditDraftPalette.text(l)),
        palette(DockIntent::DiscardDraft, W::DiscardDraft.text(l)),
        palette(DockIntent::ToggleExpand, W::ToggleExpand.text(l)),
    ]
}
