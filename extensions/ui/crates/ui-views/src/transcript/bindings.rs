//! Every transcript intent on a key or in the command palette. The table is
//! data the host's keymap and palette read; an intent that acts on one row
//! takes the focused row when it is reached by key.

use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::reference::Reference;
use systemprompt_ui_sections::artifact::{ArtifactIntent, ArtifactSay};

use super::strings::TranscriptWords as W;
use super::{RowRef, TranscriptIntent};

/// How an intent is reached without a pointer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reach {
    Chord(&'static str),
    Palette(&'static str),
}

systemprompt_ui_components::opaque_debug!(Make<I>; I);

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

impl TranscriptIntent {
    #[must_use]
    pub fn open_reference(row: RowRef) -> Self {
        let RowRef(text) = row;
        Self::OpenReference(Reference::from_row(&text))
    }
}

systemprompt_ui_components::opaque_debug!(Binding<I>; I);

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

#[must_use]
pub fn transcript_bindings() -> Vec<Binding<TranscriptIntent>> {
    transcript_bindings_in(Locale::En)
}

#[must_use]
pub fn transcript_bindings_in(locale: Locale) -> Vec<Binding<TranscriptIntent>> {
    let say = |key: W| key.text(locale);
    let list = ArtifactSay::ListTitle.text(locale);
    vec![
        chord(TranscriptIntent::ToggleRow, "Space"),
        palette(TranscriptIntent::FocusHeld, say(W::PaletteFocusHeld)),
        chord(TranscriptIntent::Retry, "Mod+R"),
        chord(TranscriptIntent::JumpToEnd, "Mod+Down"),
        palette(TranscriptIntent::JumpToEnd, say(W::PaletteJump)),
        palette(TranscriptIntent::LoadEarlier, say(W::PaletteEarlier)),
        palette(TranscriptIntent::RetryLoad, say(W::PaletteReload)),
        palette(TranscriptIntent::CopyMessage, say(W::PaletteCopy)),
        palette(TranscriptIntent::RevertTo, say(W::PaletteRevert)),
        palette(TranscriptIntent::Artifact(ArtifactIntent::ToggleList), list),
        palette(
            TranscriptIntent::open_reference,
            say(W::PaletteOpenReference),
        ),
    ]
}
