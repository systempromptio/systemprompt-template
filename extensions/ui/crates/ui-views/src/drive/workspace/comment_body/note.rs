//! The composer's note: the people a reply mentions who cannot see the
//! document. Core shares it with them as commenters in the same request
//! that stores the comment, so the note says so before Post; an author who
//! may not share is told why Post is held.

use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::mention_field::{Person, marked};
use systemprompt_ui_components::notice::InlineNotice;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::El;
use systemprompt_ui_components::typography;

use super::words::BodyWords;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComposerNote {
    pub names: String,
    pub blocked: bool,
}

#[must_use]
pub fn unshared_mentions<'a>(
    text: &str,
    people: &'a [Person],
    unshared: &[String],
) -> Vec<&'a Person> {
    let names: Vec<&str> = people.iter().map(|p| p.name.as_str()).collect();
    let mut out: Vec<&Person> = Vec::new();
    for (_, _, at) in marked(text, '@', &names, false) {
        let Some(person) = people.get(at) else {
            continue;
        };
        if unshared.contains(&person.id) && !out.iter().any(|p| p.id == person.id) {
            out.push(person);
        }
    }
    out
}

#[must_use]
pub fn composer_note(
    text: &str,
    people: &[Person],
    unshared: &[String],
    can_share: bool,
) -> Option<ComposerNote> {
    let held = unshared_mentions(text, people, unshared);
    if held.is_empty() {
        return None;
    }
    let names = held
        .iter()
        .map(|p| p.name.as_str())
        .collect::<Vec<_>>()
        .join(", ");
    Some(ComposerNote {
        names,
        blocked: !can_share,
    })
}

pub(crate) fn note_view(
    t: &Tokens,
    key: String,
    note: &ComposerNote,
    (size, locale): (SizeClass, Locale),
) -> El {
    let names = [("names", note.names.as_str())];
    if note.blocked {
        return InlineNotice::new(key, BodyWords::CannotShare.say(locale, &names))
            .size_class(size)
            .build(t);
    }
    typography::meta(t, size, BodyWords::SharedAsCommenter.say(locale, &names))
        .key(key)
        .role("status")
        .wrap()
}
