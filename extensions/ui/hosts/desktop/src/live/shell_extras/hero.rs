//! The welcome over a new session: one phrase picked once per showing,
//! never the one shown last, greeting the signed-in person by first name.

use std::time::{Instant, SystemTime, UNIX_EPOCH};

use systemprompt_device::accounts::AccountsSnapshot;
use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::theme::Tokens;
use systemprompt_ui_views::components::theme::rune::El;
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::home::hero::typing::{self, Speed};
use systemprompt_ui_views::home::hero::{
    HeroIntent, HeroPhrase, HeroState, first_name, hero_typing, pick, segments,
};

use super::{ExtrasHost, ShellExtras};

/// The phrase shown now, while the welcome is up, and the one shown last.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HeroShowing {
    last: Option<HeroPhrase>,
    showing: Option<HeroPhrase>,
    begun: Option<Instant>,
    seed: u32,
}

impl HeroShowing {
    // Why: called on every change of page: a showing picks once as it
    // begins and keeps its phrase until the welcome goes.
    pub fn follow(&mut self, shown: bool, named: bool, random: f64) -> Option<HeroPhrase> {
        if !shown {
            self.showing = None;
            self.begun = None;
            return None;
        }
        let phrase = self
            .showing
            .unwrap_or_else(|| pick(self.last, random, named));
        if self.begun.is_none() {
            self.begun = Some(Instant::now());
            self.seed = u32::try_from(random.to_bits() >> 32).unwrap_or(0);
        }
        self.showing = Some(phrase);
        self.last = Some(phrase);
        Some(phrase)
    }

    // Why: how many chars of the phrase show now; None when it is whole
    // (typed out, or motion reduced).
    #[must_use]
    pub fn typed(&self, locale: Locale, name: Option<&str>, reduced: bool) -> Option<usize> {
        let (phrase, begun) = (self.showing?, self.begun?);
        if reduced {
            return None;
        }
        let runs = segments(locale, phrase, name);
        let ms = begun.elapsed().as_secs_f64() * 1000.0;
        let speed = Speed::seeded(self.seed);
        (!typing::done(&runs, ms, speed)).then(|| typing::count(&runs, ms, speed))
    }

    // Why: the host wakes once a keystroke while this is true.
    #[must_use]
    pub fn typing(&self, locale: Locale, name: Option<&str>) -> bool {
        self.typed(locale, name, false).is_some()
    }

    #[must_use]
    pub const fn showing(&self) -> Option<HeroPhrase> {
        self.showing
    }
}

// Why: a draw in [0, 1) from the clock's nanoseconds; the phrase needs no
// more than not repeating the last.
#[must_use]
pub fn random_unit() -> f64 {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.subsec_nanos());
    f64::from(nanos) / 1_000_000_000.0
}

fn person(accounts: &AccountsSnapshot) -> Option<String> {
    let active = accounts.active.as_ref()?;
    let account = accounts.accounts.iter().find(|a| &a.id == active)?;
    first_name(account.user.as_deref()).map(str::to_owned)
}

// Why: the welcome while a showing is up, in the window's language.
#[must_use]
pub fn welcome(
    t: &'static Tokens,
    extras: &ShellExtras,
    (locale, accounts): (Locale, &AccountsSnapshot),
    (size, reduced): (SizeClass, bool),
) -> Option<El> {
    let phrase = extras.hero.showing()?;
    let state = HeroState {
        locale,
        phrase,
        name: person(accounts),
    };
    let typed = extras.hero.typed(locale, state.name.as_deref(), reduced);
    Some(hero_typing(t, &state, size, typed))
}

pub fn hero_intent<S: ExtrasHost>(s: &mut S, intent: HeroIntent) {
    match intent {
        HeroIntent::Compose => s.focus_composer(),
    }
}

// Why: whether the welcome is still typing, so the host wakes for the next
// keystroke.
#[must_use]
pub fn typing_now(extras: &ShellExtras, (locale, accounts): (Locale, &AccountsSnapshot)) -> bool {
    extras.hero.typing(locale, person(accounts).as_deref())
}

// Why: whether the welcome may greet by name, for `follow`.
#[must_use]
pub fn named(accounts: &AccountsSnapshot) -> bool {
    person(accounts).is_some()
}
