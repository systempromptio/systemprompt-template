//! A select on rune-kit's `Select`: a combobox trigger that opens a listbox of
//! options with a check on the current one.
//!
//! Whether it is open is the caller's; the listbox mounts in the overlay layer
//! the caller passes, and the view places that layer at its root with
//! `rune_kit::root`. The listbox is anchored to the trigger, kept inside the
//! window and faded in and out.

use std::rc::Rc;
use systemprompt_ui_theme::Tokens;
use systemprompt_ui_theme::rune::El;
use systemprompt_ui_theme::rune_kit::{Placement, Select, SelectAppearance, State};

use crate::text_field;

/// What a select shows. The caller owns the current value and whether the
/// listbox is open.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectProps {
    key: String,
    label: String,
    options: Vec<String>,
    current: Option<String>,
    placeholder: String,
    open: bool,
    disabled: bool,
    invalid: bool,
    shown: State,
}

// Why: The trigger takes the text field's shell: its height, its opaque
// fill, its control radius and its one quiet edge (the danger colour while
// invalid, the disabled edge while disabled), so a form's fields and
// pickers line up and read as one family. rune-kit's field trigger is a
// shadowed box of its own height with no edge at rest.
fn shell(t: &Tokens, props: &SelectProps, trigger: El) -> El {
    let c = &t.kit.c;
    let line = if props.disabled {
        c.border_disabled
    } else if props.invalid {
        c.danger.fg
    } else {
        text_field::edge(t)
    };
    let ground = if props.open || props.shown == State::Hover {
        text_field::hover_fill(t)
    } else {
        text_field::fill(t)
    };
    trigger
        .h(text_field::height(t))
        .fill(ground)
        .radius(t.layout.control_radius)
        .border(t.layout.edge, line)
}

/// Opens (`true`) or closes (`false`) the listbox in the caller's state.
pub type OnOpen<S> = Box<dyn Fn(&mut S, bool)>;

/// Records the chosen option in the caller's state.
pub type OnChoose<S> = Box<dyn Fn(&mut S, &str)>;

crate::opaque_debug!(SelectEvents<S>; S);

/// The handlers a select calls: open or close the listbox, and choose an
/// option (the listbox closes itself after a choice through `open`).
pub struct SelectEvents<S> {
    pub open: OnOpen<S>,
    pub choose: OnChoose<S>,
}

impl SelectProps {
    pub fn new(key: impl Into<String>, label: impl Into<String>, options: Vec<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            options,
            current: None,
            placeholder: String::new(),
            open: false,
            disabled: false,
            invalid: false,
            shown: State::Rest,
        }
    }

    pub fn current(mut self, current: Option<String>) -> Self {
        self.current = current;
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub const fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub const fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub const fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    pub const fn shown(mut self, shown: State) -> Self {
        self.shown = shown;
        self
    }

    // Why: the trigger keeps the key rune-kit derives from `key`, because
    // the listbox anchors to it and focus returns to it on close.
    pub fn view<S: 'static>(
        &self,
        tokens: &Tokens,
        layer: &mut Vec<El>,
        events: SelectEvents<S>,
    ) -> El {
        let SelectEvents { open, choose } = events;
        let open = Rc::new(open);
        let (toggle, close, after) = (Rc::clone(&open), Rc::clone(&open), open);
        let opened = self.open;
        let mut select = Select::new(self.key.clone(), &self.options)
            .label(self.label.clone())
            .placeholder(self.placeholder.clone())
            .appearance(SelectAppearance::Field)
            // Why: rune-kit opens the listbox at the trigger's end; a field
            // select's options line up under the field's start.
            .placement(Placement::BottomStart)
            .open(self.open)
            .invalid(self.invalid)
            .state(self.shown)
            .disabled(self.disabled)
            .on_toggle(move |s: &mut S| toggle(s, !opened))
            .on_close(move |s: &mut S| close(s, false));
        let choose = Rc::new(choose);
        select = select.on_choose(move |s: &mut S, value: &str, _| {
            choose(s, value);
            after(s, false);
        });
        if let Some(current) = &self.current {
            select = select.current(Some(current.as_str()));
        }
        let from = layer.len();
        let trigger = shell(tokens, self, select.build(&tokens.kit, layer)).invalid(self.invalid);
        let trigger = if self.open || self.disabled || self.invalid || self.shown == State::Focus {
            trigger
        } else {
            crate::focus::ring_within(tokens, trigger)
        };
        crate::popover::fade_from(tokens, layer, from);
        trigger
    }
}
