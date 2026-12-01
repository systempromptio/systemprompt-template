//! The title bar's two side toggles: the sidebar's at its leading edge and
//! the working pane's at its trailing edge, each showing whether its side is
//! open and naming its chord, plus the chords themselves, so the window's
//! key handler asks one place which side a chord toggles.

use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{Chord, El, Icon, KeyEvent};
use systemprompt_ui_components::theme::rune_kit::shell;

use super::super::titlebar::{control_size, sized};
use super::super::{SizeClass, strings as frame_strings};
use super::{Side, WorkDispatch, WorkIntent};

pub(super) const TOGGLE_SIDEBAR: &str = "toggle-sidebar";
pub(super) const TOGGLE_PANE: &str = "toggle-pane";
pub(super) const SHOW_PANE: &str = "Show the working pane";
pub(super) const HIDE_PANE: &str = "Hide the working pane";
pub(super) const RESIZE_SIDEBAR: &str = "Resize the sidebar";
pub(super) const RESIZE_PANE: &str = "Resize the working pane";

// Why: the kit's neutral notation, as the frame's command table writes it.
pub const SIDEBAR_CHORD: &str = "Mod+B";
pub const PANE_CHORD: &str = "Mod+I";

struct Toggle {
    key: &'static str,
    glyph: &'static Icon,
    show: &'static str,
    hide: &'static str,
    chord: &'static str,
    intent: WorkIntent,
}

pub(super) const fn toggle(side: Side) -> WorkIntent {
    match side {
        Side::Sidebar => WorkIntent::ToggleSidebar,
        Side::Pane => WorkIntent::TogglePane,
    }
}

pub(super) const fn resize(side: Side, width: f32) -> WorkIntent {
    match side {
        Side::Sidebar => WorkIntent::ResizeSidebar(width),
        Side::Pane => WorkIntent::ResizePane(width),
    }
}

// Why: the open state is the element's `expanded`, not the button's look:
// a ghost button drawn expanded is a filled tile, which reads as pressed.
fn control<S: 'static>(
    t: &Tokens,
    c: Toggle,
    open: bool,
    size: SizeClass,
    send: WorkDispatch<S>,
) -> El {
    let label = if open { c.hide } else { c.show };
    let intent = c.intent;
    let button = IconButtonProps::new(c.key, c.glyph, label)
        .kind(IconButtonKind::Ghost)
        .size(control_size(size))
        .view(t, move |state: &mut S| send(state, intent.clone()));
    crate::look::tip(sized(button, t, size).expanded(open), label, Some(c.chord))
}

#[must_use]
pub fn sidebar_toggle<S: 'static>(
    t: &Tokens,
    open: bool,
    size: SizeClass,
    send: WorkDispatch<S>,
) -> El {
    let c = Toggle {
        key: TOGGLE_SIDEBAR,
        glyph: &shell::SIDEBAR,
        show: frame_strings::SHOW_SIDEBAR,
        hide: frame_strings::HIDE_SIDEBAR,
        chord: SIDEBAR_CHORD,
        intent: WorkIntent::ToggleSidebar,
    };
    control(t, c, open, size, send)
}

#[must_use]
pub fn pane_toggle<S: 'static>(t: &Tokens, open: bool, size: SizeClass, send: WorkDispatch<S>) -> El {
    let c = Toggle {
        key: TOGGLE_PANE,
        glyph: &shell::INSPECTOR,
        show: SHOW_PANE,
        hide: HIDE_PANE,
        chord: PANE_CHORD,
        intent: WorkIntent::TogglePane,
    };
    control(t, c, open, size, send)
}

// Why: the side a chord in the kit's notation toggles, if any.
#[must_use]
pub fn chord(chord: &str) -> Option<WorkIntent> {
    match chord {
        SIDEBAR_CHORD => Some(WorkIntent::ToggleSidebar),
        PANE_CHORD => Some(WorkIntent::TogglePane),
        _ => None,
    }
}

// Why: the side a key press toggles, for the window's key handler.
#[must_use]
pub fn chord_for(ev: &KeyEvent) -> Option<WorkIntent> {
    [SIDEBAR_CHORD, PANE_CHORD]
        .into_iter()
        .find(|spec| Chord::parse(spec).is_ok_and(|c| c.matches(ev)))
        .and_then(chord)
}
