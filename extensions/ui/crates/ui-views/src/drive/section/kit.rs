//! What the Drive's pages and sheets share: a press sent to the section, a
//! touch-height button, an entry's glyph and its words, and a date and a
//! size said in the page's language.

use chrono::{DateTime, Datelike, Utc};
use systemprompt_ui_components::avatar::Avatar;
use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::chip::{Chip, ChipSize};
use systemprompt_ui_components::locale::{Catalogue, Locale, Month, date};
use systemprompt_ui_components::notice::{Callout, CalloutTone};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::tabs::segmented::SegmentedProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Icon, el, icon, row};
use systemprompt_ui_components::theme::rune_kit::glyphs;
use systemprompt_ui_sections::drive::model::{Access, DocKind, EntryKind};
use systemprompt_ui_sections::drive::{DriveIntent, DriveProblem};

use super::words::DriveWords as W;
use super::{Cx, Dispatch};

pub(super) fn press<P: 'static>(
    send: Dispatch<P>,
    intent: DriveIntent,
) -> impl Fn(&mut P) + Clone + 'static {
    move |port: &mut P| send(port, intent.clone())
}

// Why: a touch target at Compact, a tool's control elsewhere.
pub(super) const fn control(size: SizeClass) -> ButtonSize {
    if size.is_compact() {
        ButtonSize::Large
    } else {
        ButtonSize::Medium
    }
}

/// A button's key, label and weight.
pub(super) type Face<'a> = (&'a str, &'a str, ButtonKind);

pub(super) fn props(
    (key, label, kind): Face<'_>,
    glyph: Option<&'static Icon>,
    size: SizeClass,
) -> ButtonProps {
    let props = ButtonProps::new(key.to_owned(), label.to_owned())
        .kind(kind)
        .size(control(size));
    match glyph {
        Some(glyph) => props.glyph(glyph),
        None => props,
    }
}

// Why: everything pressable is at least the size class's touch target.
pub(super) fn held(t: &Tokens, size: SizeClass, el: El) -> El {
    let hit = size.hit_target(t);
    el.min_h(hit).min_w(hit)
}

pub(super) fn act<P: 'static>(
    t: &Tokens,
    face: Face<'_>,
    glyph: Option<&'static Icon>,
    (size, send): Cx<P>,
    intent: DriveIntent,
) -> El {
    held(
        t,
        size,
        props(face, glyph, size).view(t, press(send, intent)),
    )
}

pub(super) const fn glyph(kind: EntryKind) -> &'static Icon {
    match kind {
        EntryKind::Folder => &glyphs::FOLDER,
        EntryKind::Document(DocKind::Markdown | DocKind::Text | DocKind::Word | DocKind::Pdf) => {
            &glyphs::FILE_TEXT
        },
        EntryKind::Document(DocKind::Image) => &glyphs::FILE_IMAGE,
        EntryKind::Document(DocKind::Sheet | DocKind::Slides | DocKind::Other) => &glyphs::FILE,
    }
}

// Why: the glyph in a box the side of a row's leading element, so every
// row's name starts on one line.
pub(super) fn tile(t: &Tokens, glyph: &'static Icon) -> El {
    let side = Avatar::default_side(t);
    el().size(side, side)
        .center()
        .a11y_hidden()
        .child(icon(glyph, t.icons.lg).color(t.kit.c.icon_muted))
}

pub(super) const fn kind_words(kind: EntryKind) -> W {
    match kind {
        EntryKind::Folder => W::Folder,
        EntryKind::Document(kind) => match kind {
            DocKind::Markdown => W::KindMarkdown,
            DocKind::Text => W::KindText,
            DocKind::Word => W::KindWord,
            DocKind::Slides => W::KindSlides,
            DocKind::Sheet => W::KindSheet,
            DocKind::Pdf => W::KindPdf,
            DocKind::Image => W::KindImage,
            DocKind::Other => W::KindOther,
        },
    }
}

pub(super) const fn access_words(access: Access) -> W {
    match access {
        Access::View => W::CanView,
        Access::Comment => W::CanComment,
        Access::Edit => W::CanEdit,
        Access::Share => W::CanShare,
        Access::Own => W::Owner,
    }
}

pub(super) fn day(locale: Locale, at: DateTime<Utc>) -> Option<String> {
    let month = Month::from_number(u8::try_from(at.month()).ok()?)?;
    Some(date(locale, at.year(), month, u8::try_from(at.day()).ok()?))
}

const UNITS: [&str; 4] = ["B", "KB", "MB", "GB"];
const STEP: u64 = 1024;

// Why: a size in the largest unit that keeps it a whole number of at least
// one; the unit letters are the same in every language the app speaks.
pub(super) fn size_words(bytes: u64) -> String {
    let mut amount = bytes;
    let mut unit = 0;
    while amount >= STEP && unit + 1 < UNITS.len() {
        amount /= STEP;
        unit += 1;
    }
    format!("{amount} {}", UNITS.get(unit).copied().unwrap_or("B"))
}

// Why: a failure said where the person is looking: what did not happen,
// the reason the section states, and the way on when there is one.
pub(super) fn failure<P: 'static>(
    t: &Tokens,
    (key, title): (&str, W),
    problem: DriveProblem,
    locale: Locale,
    (size, send): Cx<P>,
    retry: Option<DriveIntent>,
) -> El {
    let (tone, title) = if problem.is_offline() {
        (CalloutTone::Warning, W::Offline)
    } else {
        (CalloutTone::Danger, title)
    };
    let callout = Callout::new(
        key.to_owned(),
        tone,
        title.text(locale),
        problem.text(locale),
    )
    .size_class(size);
    match retry {
        Some(intent) => callout
            .action(W::Retry.text(locale), press(send, intent))
            .build(t),
        None => callout.build(t),
    }
}

// Why: one of a few, picked. Wider it is the kit's segmented control; at
// Compact that control draws under a touch target, so the same choice is a
// full-width row of selectable chips of touch height.
pub(super) fn choice<P: 'static>(
    t: &Tokens,
    (key, label): (&str, &str),
    options: Vec<String>,
    selected: Option<usize>,
    size: SizeClass,
    pick: impl Fn(&mut P, usize) + Clone + 'static,
) -> El {
    if !size.is_compact() {
        return SegmentedProps::new(key.to_owned(), label.to_owned(), options)
            .selected(selected)
            .view(t, pick);
    }
    let hit = size.hit_target(t);
    row()
        .key(key.to_owned())
        .role("radiogroup")
        .label(label.to_owned())
        .w_full()
        .gap(t.layout.space.xs)
        .flex_wrap()
        .children(options.into_iter().enumerate().map(|(at, words)| {
            let pick = pick.clone();
            Chip::new(format!("{key}-{at}"), words)
                .size(ChipSize::Md)
                .selected(selected == Some(at))
                .size_class(size)
                .on_press(move |port: &mut P| pick(port, at))
                .build(t)
                .min_h(hit)
                .grow(1.0)
        }))
}
