//! The command palette on rune-kit's `Combobox`: a searchable list of every
//! intent the app offers, ranked by Rune's fuzzy scorer over the label and
//! the group, drawn with virtual rows so a long list mounts only what shows.
//! Choosing an entry hands its intent id to the caller. Opening it on a key
//! binding is the caller's: [`open`] does it from a handler.

pub use crate::theme::rune_kit::ComboboxState as PaletteState;

use crate::theme::Tokens;
use crate::theme::rune::El;
use crate::theme::rune_kit::{Button, Combobox, ComboboxEvent, ComboboxOption, Placement};

/// One intent the palette lists. `keybind` is the binding's display text
/// (`Ctrl+K`) when it has one; `group` heads the row's detail and is
/// searched too.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaletteEntry {
    pub id: String,
    pub label: String,
    pub keybind: Option<String>,
    pub group: String,
}

impl PaletteEntry {
    pub fn new(id: impl Into<String>, label: impl Into<String>, group: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            keybind: None,
            group: group.into(),
        }
    }

    #[must_use]
    pub fn keybind(mut self, keybind: impl Into<String>) -> Self {
        self.keybind = Some(keybind.into());
        self
    }

    fn option(&self) -> ComboboxOption {
        let mut option = ComboboxOption::new(self.id.clone(), self.label.clone());
        option.detail = match &self.keybind {
            Some(bind) => format!("{} \u{b7} {bind}", self.group),
            None => self.group.clone(),
        };
        option
    }
}

// Why: Opens the palette with an empty query and its search field focused.
pub fn open(state: &mut PaletteState) {
    if !state.is_open() {
        state.step(ComboboxEvent::Toggle { current: None });
    }
}

/// Receives the chosen entry's intent id.
pub type OnIntent<S> = Box<dyn Fn(&mut S, &str)>;

/// What the palette calls: `access` reaches its state in the caller's, and
/// `intent` receives the id of the entry chosen.
pub struct PaletteEvents<S> {
    pub access: fn(&mut S) -> &mut PaletteState,
    pub intent: OnIntent<S>,
}

/// The palette's trigger in place and its list in the overlay layer.
pub struct CommandPalette<'a> {
    key: String,
    label: String,
    trigger: String,
    entries: &'a [PaletteEntry],
}

impl<'a> CommandPalette<'a> {
    pub fn new(
        key: impl Into<String>,
        label: impl Into<String>,
        entries: &'a [PaletteEntry],
    ) -> Self {
        let label = label.into();
        Self {
            key: key.into(),
            trigger: label.clone(),
            label,
            entries,
        }
    }

    // Why: the trigger reads as the command that opens the palette, with
    // its binding (`Commands  Ctrl+K`), so a pointer user learns the key.
    #[must_use]
    pub fn trigger_label(mut self, label: impl Into<String>) -> Self {
        self.trigger = label.into();
        self
    }

    pub fn build<S: 'static>(
        self,
        t: &Tokens,
        state: &PaletteState,
        events: PaletteEvents<S>,
        layer: &mut Vec<El>,
    ) -> El {
        let PaletteEvents { access, intent } = events;
        let options: Vec<ComboboxOption> = self.entries.iter().map(PaletteEntry::option).collect();
        let trigger = Button::new(self.trigger).build(&t.kit);
        let trigger = crate::motion::pressable(t, trigger);
        Combobox::new(self.key, state, &options, move |s: &mut S| access(s))
            .label(self.label.clone())
            .search_label(self.label)
            .trigger(trigger)
            .placement(Placement::BottomStart)
            .animate_filtering(true)
            .on_choose(move |s: &mut S, id: &str, _| intent(s, id))
            .build(&t.kit, layer)
    }
}
