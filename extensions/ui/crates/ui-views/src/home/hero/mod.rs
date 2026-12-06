//! The new session's welcome: the brand mark above one phrase, its accented
//! words in the accent ink, greeting the person by first name when there is
//! one.
//!
//! The host picks the phrase (`pick`, never the one shown last) once per
//! showing and keeps it across a change of language. The phrase is the
//! page's heading; the composer below it is the prompt, which the welcome's
//! one intent hands focus to.

mod phrase;
mod strings;
pub mod typing;

pub use phrase::{HeroPhrase, HeroSegment, first_name, pick, plain, segments};

use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::surface::brand_mark;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::text::Span;
use systemprompt_ui_components::theme::rune::{El, col, rich};
use systemprompt_ui_components::typography::TextRole;

use crate::transcript::{Binding, IntoMake, Make, chord, palette};
use strings::HeroWords;

pub const HERO_KEY: &str = "hero";
pub const HERO_PHRASE_KEY: &str = "hero-phrase";
pub const HERO_MARK_KEY: &str = "hero-mark";

// Why: the mark at two and three icon steps, so it reads as the brand on a
// phone and a desktop alike rather than as a control.
const MARK_COMPACT: f32 = 2.0;
const MARK_WIDE: f32 = 3.0;

/// What a key or the palette asks of the welcome.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeroIntent {
    Compose,
}

/// What the welcome draws: its phrase, the person's first name and the
/// language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeroState {
    pub locale: Locale,
    pub phrase: HeroPhrase,
    pub name: Option<String>,
}

impl IntoMake<Self> for HeroIntent {
    fn into_make(self) -> Make<Self> {
        Make::Plain(self)
    }
}

#[must_use]
pub fn hero_bindings_in(locale: Locale) -> Vec<Binding<HeroIntent>> {
    vec![
        chord(HeroIntent::Compose, "Mod+L"),
        palette(HeroIntent::Compose, HeroWords::Compose.text(locale)),
    ]
}

// Why: the caret that follows the typed text; it goes when the phrase is
// whole.
const CARET: &str = "\u{258F}";

// Why: the label always holds the whole phrase; the drawn text is the typed
// part and a caret while `typed` is a count of chars, the whole phrase when
// it is None.
fn phrase(t: &Tokens, state: &HeroState, size: SizeClass, typed: Option<usize>) -> El {
    let runs = segments(state.locale, state.phrase, state.name.as_deref());
    let whole = plain(&runs);
    let accent = Tone::Accent.colors(t).fg;
    let mut at = 0;
    let mut spans = Vec::new();
    let mut shown = String::new();
    let drawn: Vec<HeroSegment> =
        typed.map_or_else(|| runs.clone(), |n| typing::visible_count(&runs, n));
    for run in &drawn {
        let end = at + run.text.len();
        if run.mark {
            spans.push(Span::new(at, end).color(accent));
        }
        shown.push_str(&run.text);
        at = end;
    }
    if typed.is_some() {
        spans.push(Span::new(at, at + CARET.len()).color(accent));
        shown.push_str(CARET);
    }
    rich(shown, spans)
        .key(HERO_PHRASE_KEY)
        .role("heading")
        .level(1)
        .label(whole)
        .font(TextRole::PageTitle.style(t, size))
        .color(t.kit.c.text_base)
        .wrap()
}

#[must_use]
pub fn hero(t: &Tokens, state: &HeroState, size: SizeClass) -> El {
    hero_typing(t, state, size, None)
}

// Why: the welcome with `typed` chars of its phrase showing and a caret, or
// the whole phrase when None (done, or motion reduced).
#[must_use]
pub fn hero_typing(t: &Tokens, state: &HeroState, size: SizeClass, typed: Option<usize>) -> El {
    let scale = if size.is_compact() {
        MARK_COMPACT
    } else {
        MARK_WIDE
    };
    let s = &t.layout.space;
    col()
        .key(HERO_KEY)
        .role("banner")
        .label(HeroWords::Label.text(state.locale))
        .w_full()
        .center()
        .gap(if size.is_compact() { s.md } else { s.lg })
        .px(s.md)
        .child(brand_mark(t, HERO_MARK_KEY, t.icons.lg * scale))
        .child(phrase(t, state, size, typed))
}
