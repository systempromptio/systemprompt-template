//! The phone Library: the Drive in one column. Scopes as a segmented
//! header, search, the list with pictures and pull to refresh, and a pushed
//! reader with the document, its comments and who it is shared with.

mod act;
mod comments;
mod list;
mod reader;
mod share;
mod strings;
#[cfg(test)]
mod tests;

pub(crate) use list::library;
pub(crate) use reader::reader;

use systemprompt_ui_components::locale::{Arg, Catalogue};

use crate::state::PhoneState;
use strings::LibraryWords;

pub(crate) fn library_title(s: &PhoneState) -> &'static str {
    word(s, LibraryWords::Title)
}

pub(crate) fn reader_title(s: &PhoneState) -> String {
    s.library.reader.detail.as_ref().map_or_else(
        || word(s, LibraryWords::PaneRead).to_owned(),
        |detail| detail.document.name.clone(),
    )
}

// Why: what a request the phone's client has no call for answers.
pub(crate) fn not_offered(s: &PhoneState) -> &'static str {
    word(s, LibraryWords::NotOffered)
}

fn word(s: &PhoneState, key: LibraryWords) -> &'static str {
    key.text(s.locale)
}

fn say(s: &PhoneState, key: LibraryWords, args: &[Arg<'_>]) -> String {
    key.say(s.locale, args)
}
