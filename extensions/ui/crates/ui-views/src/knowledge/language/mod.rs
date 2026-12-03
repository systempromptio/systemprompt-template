//! A knowledge document's language switch, as `DynWork`'s Brain offers it.
//!
//! The languages of the space with the variants this document has, the
//! ones not written yet marked as such, and the notice a reader gets when
//! the language asked for has no variant and another is shown in its
//! place, with the offer to write the missing one from the shown one.

mod bindings;
mod words;

pub use bindings::knowledge_language_bindings;

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::glyphs;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::notice::InlineNotice;
use systemprompt_ui_components::select::{SelectEvents, SelectProps};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col};

use crate::governance::touch_height;
use crate::transcript::RowRef;
use words::{LanguageWords as W, say};

pub const KNOWLEDGE_LANGUAGE_KEY: &str = "knowledge-language";
pub const KNOWLEDGE_FALLBACK_KEY: &str = "knowledge-language-fallback";

/// One language of the space, and the revision of this document's variant
/// in it, or none when it is not written yet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LanguageVariant {
    pub lang: String,
    pub revision: Option<i32>,
}

/// The language asked for and the one shown in its place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LanguageFallback {
    pub asked: String,
    pub shown: String,
}

/// The language switch's state.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct KnowledgeLanguages {
    pub locale: Locale,
    pub current: String,
    pub variants: Vec<LanguageVariant>,
    pub fallback: Option<LanguageFallback>,
    pub open: bool,
    pub can_create: bool,
    pub creating: bool,
}

/// What a press or a key on the language switch asks the host to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KnowledgeLanguageIntent {
    OpenMenu,
    CloseMenu,
    // Why: the language code to read; the host reads that variant, or
    // the fallback when it is missing.
    Choose(RowRef),
    // Why: the language code to copy from; the target is the fallback's
    // asked language.
    CreateFrom(RowRef),
}

/// How the language switch hands an intent to the host's state.
pub type LanguageSend<S> = fn(&mut S, KnowledgeLanguageIntent);

// Why: a language's own name where the locale catalogue knows it, its
// code otherwise.
#[must_use]
pub fn language_name(code: &str) -> String {
    Locale::parse(code).map_or_else(|| code.to_uppercase(), |l| l.endonym().to_owned())
}

impl KnowledgeLanguages {
    fn label(&self, v: &LanguageVariant) -> String {
        let name = language_name(&v.lang);
        if v.revision.is_some() {
            return name;
        }
        say(W::Missing, self.locale, &[("language", &name)])
    }

    fn fallback_line(&self, f: &LanguageFallback) -> String {
        let (asked, shown) = (language_name(&f.asked), language_name(&f.shown));
        let args = [("asked", asked.as_str()), ("shown", shown.as_str())];
        if self.creating {
            return say(W::Creating, self.locale, &args);
        }
        say(W::Fallback, self.locale, &args)
    }
}

// Why: at Compact the switch is a touch-sized button that unfolds the
// languages as buttons, as a field select's trigger is shorter than a touch
// target.
fn compact<S: 'static>(t: &Tokens, model: &KnowledgeLanguages, send: LanguageSend<S>) -> El {
    let l = model.locale;
    let current = model
        .variants
        .iter()
        .find(|v| v.lang == model.current)
        .map_or_else(|| language_name(&model.current), |v| model.label(v));
    let toggle = if model.open {
        KnowledgeLanguageIntent::CloseMenu
    } else {
        KnowledgeLanguageIntent::OpenMenu
    };
    let height = touch_height(t, SizeClass::Compact);
    let mut out = col()
        .key(KNOWLEDGE_LANGUAGE_KEY)
        .role("group")
        .label(W::Language.text(l))
        .w_full()
        .gap(t.layout.space.xs)
        .child(
            ButtonProps::new(format!("{KNOWLEDGE_LANGUAGE_KEY}-toggle"), current)
                .kind(ButtonKind::Secondary)
                .glyph(&glyphs::GLOBE)
                .view(t, move |s: &mut S| send(s, toggle.clone()))
                .min_h(height),
        );
    if !model.open {
        return out;
    }
    for v in &model.variants {
        let code = RowRef(v.lang.clone());
        out = out.child(
            ButtonProps::new(
                format!("{KNOWLEDGE_LANGUAGE_KEY}-{}", v.lang),
                model.label(v),
            )
            .kind(ButtonKind::Ghost)
            .view(t, move |s: &mut S| {
                send(s, KnowledgeLanguageIntent::Choose(code.clone()));
            })
            .min_h(height),
        );
    }
    out
}

pub fn knowledge_language<S: 'static>(
    t: &Tokens,
    model: &KnowledgeLanguages,
    (size, send): (SizeClass, LanguageSend<S>),
    layer: &mut Vec<El>,
) -> El {
    if size.is_compact() {
        return compact(t, model, send);
    }
    let labels: Vec<String> = model.variants.iter().map(|v| model.label(v)).collect();
    let codes: Vec<String> = model.variants.iter().map(|v| v.lang.clone()).collect();
    let current = model
        .variants
        .iter()
        .find(|v| v.lang == model.current)
        .map(|v| model.label(v));
    let picked = labels.clone();
    let events = SelectEvents {
        open: Box::new(move |s: &mut S, open: bool| {
            let intent = if open {
                KnowledgeLanguageIntent::OpenMenu
            } else {
                KnowledgeLanguageIntent::CloseMenu
            };
            send(s, intent);
        }),
        choose: Box::new(move |s: &mut S, label: &str| {
            if let Some(i) = picked.iter().position(|p| p == label) {
                send(s, KnowledgeLanguageIntent::Choose(RowRef(codes[i].clone())));
            }
        }),
    };
    SelectProps::new(
        KNOWLEDGE_LANGUAGE_KEY,
        W::Language.text(model.locale),
        labels,
    )
    .current(current)
    .open(model.open)
    .disabled(model.variants.len() < 2)
    .view(t, layer, events)
}

// Why: the notice sits above the body, apart from the switch in the
// toolbar, so the page places it.
pub fn knowledge_language_fallback<S: 'static>(
    t: &Tokens,
    model: &KnowledgeLanguages,
    size: SizeClass,
    send: LanguageSend<S>,
) -> Option<El> {
    let f = model.fallback.as_ref()?;
    let mut line = model.fallback_line(f);
    if !model.can_create {
        line = format!("{line} {}", W::NoRights.text(model.locale));
    }
    let notice = InlineNotice::new(KNOWLEDGE_FALLBACK_KEY, line)
        .size_class(size)
        .build(t);
    let mut out = col().w_full().gap(t.layout.space.xs).child(notice);
    if model.can_create && !model.creating {
        let (asked, shown) = (language_name(&f.asked), language_name(&f.shown));
        let label = say(
            W::CreateFrom,
            model.locale,
            &[("asked", asked.as_str()), ("shown", shown.as_str())],
        );
        let from = f.shown.clone();
        out = out.child(
            ButtonProps::new(format!("{KNOWLEDGE_FALLBACK_KEY}-create"), label)
                .kind(ButtonKind::Secondary)
                .view(t, move |s: &mut S| {
                    send(s, KnowledgeLanguageIntent::CreateFrom(RowRef(from.clone())));
                })
                .min_h(touch_height(t, size)),
        );
    }
    Some(out)
}
