//! The gate spike's view, as the Android host's: a heading, then at the
//! bottom of the screen a text field the soft keyboard types into, a button
//! that counts presses, and a line repeating the field so a screenshot shows
//! the text reached the state. The bottom padding is the larger of the safe
//! area and the keyboard inset, so the keyboard pushes the field and the
//! button up rather than covering them.
//!
//! Drawn with `ui-components`' text field and button in the installed theme.
//! `sp_ui_spike_create` mounts it on the shell's layer.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::current;
use systemprompt_ui_components::theme::rune::{Cx, El, TextEdit, col, spacer, text};

pub const TITLE: &str = "Enterprise Demo";
pub const SIZE: (f32, f32) = (402.0, 874.0);
pub const TITLE_KEY: &str = "title";
pub const FIELD_KEY: &str = "note";
/// The key `TextFieldProps` gives the field's input control.
pub const INPUT_KEY: &str = "note-input";
pub const FIELD_LABEL: &str = "Note";
pub const PLACEHOLDER: &str = "Type a note";
pub const BUTTON_KEY: &str = "send";
pub const BUTTON_LABEL: &str = "Send";
pub const ECHO_KEY: &str = "echo";

#[derive(Debug)]
pub struct State {
    pub note: TextEdit,
    pub presses: u32,
}

impl Default for State {
    fn default() -> Self {
        Self {
            note: TextEdit::new(""),
            presses: 0,
        }
    }
}

pub fn echo_line(s: &State) -> String {
    format!("Typed: {} | Sent {} times", s.note.text, s.presses)
}

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    let tokens = current().tokens(cx.system_dark());
    let kit = &tokens.kit;
    let [top, right, bottom, left] = cx.safe_area();
    let bottom = bottom.max(cx.keyboard_inset());
    let pad = tokens.layout.space.lg;
    let title = text(TITLE)
        .key(TITLE_KEY)
        .role("heading")
        .font(kit.ty.ui)
        .color(kit.c.text_base);
    let field = TextFieldProps::new(FIELD_KEY, FIELD_LABEL)
        .placeholder(PLACEHOLDER)
        .view(tokens, &s.note, |s: &mut State| &mut s.note);
    let button = ButtonProps::new(BUTTON_KEY, BUTTON_LABEL)
        .kind(ButtonKind::Primary)
        .view(tokens, |s: &mut State| s.presses += 1);
    let echo = text(echo_line(s))
        .key(ECHO_KEY)
        .font(kit.ty.ui)
        .color(kit.c.text_base);
    col()
        .w_full()
        .h_full()
        .pt(pad + top)
        .pr(pad + right)
        .pb(pad + bottom)
        .pl(pad + left)
        .gap(tokens.layout.space.md)
        .fill(kit.c.page)
        .child(title)
        .child(spacer())
        .child(field)
        .child(button)
        .child(echo)
}

/// Mounts the spike view on the shell's layer, in the embedded systemprompt
/// theme; null on failure (`sp_ui_last_error` says why).
///
/// # Safety
/// As `abi::create`: `config` is valid and its layer outlives the host.
#[cfg(target_vendor = "apple")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sp_ui_spike_create(
    config: *const crate::abi::SpHostConfig,
) -> *mut crate::abi::SpHost {
    use systemprompt_ui_components::theme::rune::AppSpec;
    use systemprompt_ui_components::theme::{Embedded, UiTheme, install};

    let theme = UiTheme::embedded(Embedded::Systemprompt);
    install(theme);
    let spec = AppSpec::<State> {
        fonts: theme.fonts(),
        families: theme.families(),
        ..AppSpec::new(TITLE, SIZE, State::default, view)
    };
    // SAFETY: the caller upholds `abi::create`'s contract.
    unsafe { crate::abi::create(config, &spec, State::default()) }
}
