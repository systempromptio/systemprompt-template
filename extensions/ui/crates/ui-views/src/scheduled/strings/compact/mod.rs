//! The Scheduled list's words at Compact, where the phone calls a routine a
//! schedule in every place it names one; a wider window keeps the desktop's
//! "task". [`word_at`] picks by the size class the view is drawn at.

use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;

use super::ScheduledWords;

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    pub enum CompactWords {
        TabMine,
        NewTask,
        Search,
        Loading,
        Empty,
        NoMatch,
        Offline,
        FailedTitle,
        RefusedTitle,
    }
}

impl Catalogue for CompactWords {
    fn text(self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => en::text(self),
            Locale::Es => es::text(self),
            Locale::Fr => fr::text(self),
            Locale::Nl => nl::text(self),
        }
    }
}

const fn compact(key: ScheduledWords) -> Option<CompactWords> {
    Some(match key {
        ScheduledWords::TabMine => CompactWords::TabMine,
        ScheduledWords::NewTask => CompactWords::NewTask,
        ScheduledWords::Search => CompactWords::Search,
        ScheduledWords::Loading => CompactWords::Loading,
        ScheduledWords::Empty => CompactWords::Empty,
        ScheduledWords::NoMatch => CompactWords::NoMatch,
        ScheduledWords::Offline => CompactWords::Offline,
        ScheduledWords::FailedTitle => CompactWords::FailedTitle,
        ScheduledWords::RefusedTitle => CompactWords::RefusedTitle,
        _ => return None,
    })
}

#[must_use]
pub fn word_at(locale: Locale, size: SizeClass, key: ScheduledWords) -> &'static str {
    match compact(key).filter(|_| size.is_compact()) {
        Some(words) => words.text(locale),
        None => key.text(locale),
    }
}
