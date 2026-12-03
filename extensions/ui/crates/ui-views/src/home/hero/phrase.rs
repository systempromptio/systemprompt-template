//! Which welcome phrase shows, and the phrase cut into plain and accented
//! runs with the name in place.

use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::strings::HeroWords;

/// One welcome phrase, the same in every language.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HeroPhrase {
    Start,
    Hello,
    Today,
    Next,
    Hands,
    Help,
}

impl HeroPhrase {
    pub const ALL: [Self; 6] = [
        Self::Start,
        Self::Hello,
        Self::Today,
        Self::Next,
        Self::Hands,
        Self::Help,
    ];

    // Why: the one phrase that greets by name, offered only with a name.
    #[must_use]
    pub const fn names(self) -> bool {
        matches!(self, Self::Hello)
    }

    const fn words(self) -> HeroWords {
        match self {
            Self::Start => HeroWords::Start,
            Self::Hello => HeroWords::Hello,
            Self::Today => HeroWords::Today,
            Self::Next => HeroWords::Next,
            Self::Hands => HeroWords::Hands,
            Self::Help => HeroWords::Help,
        }
    }
}

/// A run of the phrase, accented or plain.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeroSegment {
    pub text: String,
    pub mark: bool,
}

// Why: a random phrase other than the one shown last; the greeting only
// with a name. `random` is in [0, 1), as the host's generator gives it.
#[must_use]
pub fn pick(last: Option<HeroPhrase>, random: f64, named: bool) -> HeroPhrase {
    let open: Vec<HeroPhrase> = HeroPhrase::ALL
        .into_iter()
        .filter(|p| Some(*p) != last && (named || !p.names()))
        .collect();
    let slots = open.len();
    let mut at = 0;
    // Why: walk the slots rather than cast the float, so no precision lint
    // and no index past the end.
    let mut floor = 0.0;
    for step in 0..slots {
        if random.clamp(0.0, 1.0) >= floor {
            at = step;
        }
        floor += 1.0 / f64::from(u8::try_from(slots).unwrap_or(u8::MAX));
    }
    open.get(at).copied().unwrap_or(HeroPhrase::Start)
}

// Why: the first word of the account's display name; an email is not a
// name and gives none.
#[must_use]
pub fn first_name(user: Option<&str>) -> Option<&str> {
    let first = user?.split_whitespace().next()?;
    (!first.contains('@')).then_some(first)
}

#[must_use]
pub fn segments(locale: Locale, phrase: HeroPhrase, name: Option<&str>) -> Vec<HeroSegment> {
    let said = phrase
        .words()
        .say(locale, &[("name", name.unwrap_or_default())]);
    let mut out = Vec::new();
    let mut rest = said.as_str();
    while !rest.is_empty() {
        let (plain, after) = rest.split_once('[').unwrap_or((rest, ""));
        if !plain.is_empty() {
            out.push(HeroSegment {
                text: plain.to_owned(),
                mark: false,
            });
        }
        let (marked, tail) = after.split_once(']').unwrap_or((after, ""));
        if !marked.is_empty() {
            out.push(HeroSegment {
                text: marked.to_owned(),
                mark: true,
            });
        }
        rest = tail;
    }
    out
}

#[must_use]
pub fn plain(segments: &[HeroSegment]) -> String {
    segments.iter().map(|s| s.text.as_str()).collect()
}
