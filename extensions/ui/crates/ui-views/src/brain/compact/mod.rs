//! The Brain drawn from its section as grouped Compact content, for a host
//! whose chrome owns the title and the scroll: what was last done or
//! refused, the two lists (the facts under their filter and search, the
//! proposals to review), one fact as its own page ([`fact_cards`]) and what
//! stands over the page as content a host presents its own way ([`forms`]).

mod fact;
mod facts;
pub mod forms;
mod look;
mod review;
mod words;

use chrono::{DateTime, Utc};
use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::notice::{Callout, CalloutTone, InlineNotice};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col, row};
use systemprompt_ui_sections::brain::{BrainIntent, BrainLoad, BrainState, BrainTab};

pub use fact::{FACT_CARD_KEY, fact_cards};
pub use facts::{ADD_KEY, FILTER_ROW_KEY, SEARCH_KEY};
pub use look::{status_key, status_tone, status_words};
pub use words::BrainCards;

use self::words::BrainCards as W;
use crate::compact::Action;

pub const FACT_CARDS_KEY: &str = "brain-facts";
pub const TABS_KEY: &str = "brain-tabs";

/// How a Brain card reaches its host: the section inside the host's state,
/// for the fields a form edits, and the way an intent is handed over.
#[derive(Debug)]
pub struct Section<S> {
    pub state: for<'a> fn(&'a mut S) -> &'a mut BrainState,
    pub send: fn(&mut S, BrainIntent),
}

impl<S> Clone for Section<S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S> Copy for Section<S> {}

// Why: the host's clock, the size it draws at and the section's language,
// read once per draw.
type At = (DateTime<Utc>, SizeClass, Locale);

fn press<S: 'static>(host: Section<S>, intent: BrainIntent) -> impl Fn(&mut S) + 'static {
    move |state: &mut S| (host.send)(state, intent.clone())
}

fn notice(t: &Tokens, state: &BrainState, size: SizeClass) -> Option<El> {
    let said = state.notice.as_ref()?.text(state.locale);
    Some(
        InlineNotice::new("brain-notice", said)
            .size_class(size)
            .build(t)
            .live_region(LiveRegion::Polite),
    )
}

fn tabs<S: 'static>(t: &Tokens, state: &BrainState, size: SizeClass, host: Section<S>) -> El {
    let l = state.locale;
    let waiting = state.open_proposals();
    let review = if waiting == 0 {
        W::Review.text(l).to_owned()
    } else {
        W::ReviewCount.say(l, &[("count", &waiting.to_string())])
    };
    let tab = |key: &str, words: &str, tab: BrainTab| {
        let kind = if state.tab == tab {
            ButtonKind::Secondary
        } else {
            ButtonKind::Ghost
        };
        action(
            t,
            (key, words, kind),
            (false, false, size),
            host,
            BrainIntent::Tab(tab),
        )
        .grow(1.0)
    };
    row()
        .key(TABS_KEY)
        .role("tablist")
        .label(W::Tabs.text(l))
        .w_full()
        .gap(t.layout.space.xs)
        .child(tab("brain-tab-facts", W::Facts.text(l), BrainTab::Facts))
        .child(tab("brain-tab-review", &review, BrainTab::Review))
}

fn action<S: 'static>(
    t: &Tokens,
    (key, words, kind): (&str, &str, ButtonKind),
    (busy, disabled, size): (bool, bool, SizeClass),
    host: Section<S>,
    intent: BrainIntent,
) -> El {
    Action {
        key,
        words,
        kind,
        busy,
        disabled,
    }
    .build(t, size, press(host, intent))
}

// Why: `now` is the host's clock; a view never reads one. A brain the
// instance has not enabled, or a host that withholds it, is its reason and
// nothing to press.
pub fn brain_cards<S: 'static>(
    t: &Tokens,
    state: &BrainState,
    now: DateTime<Utc>,
    size: SizeClass,
    host: Section<S>,
) -> Vec<El> {
    let l = state.locale;
    if let BrainLoad::Refused { reason } = state.load() {
        return vec![
            Callout::new(
                "brain-refused",
                CalloutTone::Info,
                W::NotHere.text(l).to_owned(),
                reason,
            )
            .size_class(size)
            .build(t),
        ];
    }
    let at = (now, size, l);
    let (label, body) = match state.tab {
        BrainTab::Facts => (W::Facts, facts::facts(t, state, at, host)),
        BrainTab::Review => (W::Review, review::proposals(t, state, at, host)),
    };
    let mut out: Vec<El> = notice(t, state, size).into_iter().collect();
    out.push(tabs(t, state, size, host));
    out.push(
        col()
            .key(FACT_CARDS_KEY)
            .role("region")
            .label(label.text(l))
            .w_full()
            .gap(t.layout.space.sm)
            .children(body),
    );
    out
}
