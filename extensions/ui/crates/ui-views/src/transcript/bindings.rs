//! Every transcript intent on a key or in the command palette. The table is
//! data the host's keymap and palette read; an intent that acts on one row
//! takes the focused row when it is reached by key.

use super::{RowRef, TranscriptIntent};

/// How an intent is reached without a pointer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reach {
    Chord(&'static str),
    Palette(&'static str),
}

/// An intent as a table holds it: whole, or made from the row it acts on.
pub enum Make<I> {
    Plain(I),
    Targeted(Box<dyn Fn(RowRef) -> I>),
}

/// An intent value, or a constructor taking the row it acts on.
pub trait IntoMake<I> {
    fn into_make(self) -> Make<I>;
}

impl<I, F: Fn(RowRef) -> I + 'static> IntoMake<I> for F {
    fn into_make(self) -> Make<I> {
        Make::Targeted(Box::new(self))
    }
}

impl IntoMake<Self> for TranscriptIntent {
    fn into_make(self) -> Make<Self> {
        Make::Plain(self)
    }
}

/// One entry of an intent table.
pub struct Binding<I> {
    pub make: Make<I>,
    pub reach: Reach,
}

impl<I: Clone> Binding<I> {
    // Why: a row intent reached by key needs a row; without one in focus
    // the binding does nothing rather than guessing.
    #[must_use]
    pub fn intent(&self, focused: Option<RowRef>) -> Option<I> {
        match &self.make {
            Make::Plain(intent) => Some(intent.clone()),
            Make::Targeted(make) => focused.map(make.as_ref()),
        }
    }
}

pub fn chord<I>(make: impl IntoMake<I>, keys: &'static str) -> Binding<I> {
    Binding {
        make: make.into_make(),
        reach: Reach::Chord(keys),
    }
}

pub fn palette<I>(make: impl IntoMake<I>, title: &'static str) -> Binding<I> {
    Binding {
        make: make.into_make(),
        reach: Reach::Palette(title),
    }
}

// Why: the card draws these as keycaps beside its buttons, so the table
// and the card name one binding.
pub const APPROVE_KEYS: &str = "Cmd+Enter";
pub const DENY_KEYS: &str = "Cmd+Backspace";

#[must_use]
pub fn transcript_bindings() -> Vec<Binding<TranscriptIntent>> {
    vec![
        chord(TranscriptIntent::ToggleRow, "Space"),
        chord(TranscriptIntent::Approve, APPROVE_KEYS),
        chord(TranscriptIntent::Deny, DENY_KEYS),
        palette(
            TranscriptIntent::AlwaysAllow,
            "Always allow requests like this",
        ),
        palette(
            TranscriptIntent::CancelAlways,
            "Keep asking for requests like this",
        ),
        palette(TranscriptIntent::ApproveAlways, "Confirm always allow"),
        chord(TranscriptIntent::Retry, "Cmd+R"),
        chord(TranscriptIntent::JumpToEnd, "Cmd+Down"),
        palette(TranscriptIntent::JumpToEnd, "Jump to the latest message"),
        palette(TranscriptIntent::LoadEarlier, "Load earlier messages"),
        palette(TranscriptIntent::RetryLoad, "Reload the conversation"),
    ]
}
