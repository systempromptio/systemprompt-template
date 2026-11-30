//! What a key does to the head request, in the approval card's own scheme:
//! Mod+Enter approves (or confirms widening), Mod+Backspace denies, A opens
//! widening and Escape backs out of it; at Compact, Escape with nothing to
//! back out of lowers the sheet, as system Back does. A question takes
//! Enter to answer, Escape to skip, a digit to pick and Down to walk into its
//! options. Once nothing else asks, focus goes back to the composer.

use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::rune::{Key, KeyEvent, Tx};

use super::{DockHost, DockIntent, DockRequest, DockState, option_ref};
use crate::composer::INPUT_KEY;
use crate::transcript::RowRef;

// Why: Mod is the platform's command key, Ctrl off macOS; either is taken
// so the binding the card's tooltips name works on every desktop.
const fn modded(ev: &KeyEvent) -> bool {
    ev.mods.cmd || ev.mods.ctrl
}

fn approval_intent(
    dock: &DockState,
    call: RowRef,
    ev: &KeyEvent,
    size: SizeClass,
) -> Option<DockIntent> {
    let widening = dock.is_widening(&call.0);
    Some(match &ev.key {
        Key::Enter if modded(ev) && widening => DockIntent::ConfirmWiden(call),
        Key::Enter if modded(ev) => DockIntent::Approve(call),
        Key::Backspace if modded(ev) && !widening => DockIntent::Deny(call),
        Key::Text(c) if !modded(ev) && c.eq_ignore_ascii_case("a") && !widening => {
            DockIntent::Widen(call)
        },
        Key::Escape if widening => DockIntent::CancelWiden(call),
        Key::Escape if size.is_compact() && !dock.is_lowered() => DockIntent::Collapse,
        _ => return None,
    })
}

pub(super) fn intent_for(
    dock: &DockState,
    ev: &KeyEvent,
    size: SizeClass,
    tx: &mut Tx,
) -> Option<Vec<DockIntent>> {
    let head = dock.head()?;
    let call = RowRef(head.call().to_owned());
    if ev.mods.alt {
        return None;
    }
    let q = match head {
        DockRequest::Approval(_) => return approval_intent(dock, call, ev, size).map(|i| vec![i]),
        DockRequest::Question(q) => q,
    };
    let intents = match &ev.key {
        Key::Escape => vec![DockIntent::Dismiss(call)],
        Key::Enter => vec![DockIntent::Answer(call)],
        Key::Down if !modded(ev) => {
            tx.focus(option_ref(&q.call, 0).0, true);
            return Some(Vec::new());
        },
        Key::Text(c) if !modded(ev) => {
            let n: usize = c.parse().ok().filter(|n| (1..=9).contains(n))?;
            let multiple = q.current().is_some_and(|x| x.multiple);
            let pick = DockIntent::ToggleOption(option_ref(&q.call, n - 1));
            if multiple {
                vec![pick]
            } else {
                vec![pick, DockIntent::Answer(call)]
            }
        },
        _ => return None,
    };
    Some(intents)
}

pub(super) fn on_key<S: 'static>(
    host: DockHost<S>,
    size: SizeClass,
    state: &mut S,
    ev: &KeyEvent,
    tx: &mut Tx,
) -> bool {
    let Some(intents) = intent_for((host.state)(state), ev, size, tx) else {
        return false;
    };
    for intent in intents {
        (host.send)(state, intent);
    }
    let dock = (host.state)(state);
    let asking = dock.requests.iter().any(|r| !r.in_flight());
    if dock.head().is_some_and(DockRequest::in_flight) && !asking {
        tx.focus_when_shown(INPUT_KEY, true);
    }
    true
}
