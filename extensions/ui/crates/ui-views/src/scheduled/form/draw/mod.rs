//! The routine form drawn: what it does, when and where it runs, its
//! inputs, outputs and credentials, whether it is active, and the footer
//! with Save and Cancel; the discard confirm in the overlay layer.

mod attach;
mod footer;
mod rest;
mod what;
mod when;
mod zone;

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::glyphs;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::notice::InlineNotice;
use systemprompt_ui_components::page::{Measure, Page, Place, gutter};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, ScrollSpec, col, row};
use systemprompt_ui_components::typography;

use super::intent::{RoutineFormHost, RoutineFormIntent as I, dispatch};
use super::model::{FormLoad, FormMode, RoutineForm};
use super::schedule::CronFault;
use super::validate::{FormProblem, Found, shown};
use super::words::{RoutineFormWords as W, one};
use crate::governance::touch_height;
use crate::scheduled::model::PageChrome;

pub const ROUTINE_FORM_KEY: &str = "routine-form";
pub const ROUTINE_PAGE_KEY: &str = "routine-page";

// Why: the size a section draws at and the problems the form shows now,
// read once per draw.
pub(super) type At<'a> = (SizeClass, &'a Found);

pub(super) fn say(locale: Locale, word: W) -> &'static str {
    word.text(locale)
}

const fn cron_word(fault: CronFault) -> W {
    match fault {
        CronFault::Count => W::ErrCronCount,
        CronFault::Minute => W::ErrCronMinute,
        CronFault::Hour => W::ErrCronHour,
        CronFault::Day => W::ErrCronDay,
        CronFault::Month => W::ErrCronMonth,
        CronFault::Weekday => W::ErrCronWeekday,
        CronFault::Never => W::ErrCronNever,
    }
}

// Why: a problem in the person's language.
pub(super) fn problem_text(locale: Locale, problem: &FormProblem) -> String {
    let word = match problem {
        FormProblem::RowsRepeated(rows) => {
            return one(W::ErrRows, locale, ("rows", &rows.join(", ")));
        },
        FormProblem::CredentialsStale(names) => {
            return one(W::ErrCredentials, locale, ("names", &names.join(", ")));
        },
        FormProblem::NameRequired => W::ErrName,
        FormProblem::PromptRequired => W::ErrPrompt,
        FormProblem::AgentRequired => W::ErrAgent,
        FormProblem::Time => W::ErrTime,
        FormProblem::Days => W::ErrDays,
        FormProblem::Day => W::ErrDay,
        FormProblem::CronEmpty => W::ErrCronEmpty,
        FormProblem::Cron(fault) => cron_word(*fault),
        FormProblem::Interval => W::ErrInterval,
        FormProblem::Zone => W::ErrZone,
        FormProblem::OncePast => W::ErrOncePast,
        FormProblem::CloudUnavailable => W::ErrCloud,
        FormProblem::RowNameMissing => W::ErrRowName,
    };
    word.text(locale).to_owned()
}

pub(super) fn button<S: 'static>(
    t: &Tokens,
    (key, label, kind): (&str, &str, ButtonKind),
    (disabled, busy, size): (bool, bool, SizeClass),
    press: impl Fn(&mut S) + 'static,
) -> El {
    ButtonProps::new(key.to_owned(), label.to_owned())
        .kind(kind)
        .size(ButtonSize::Small)
        .disabled(disabled || busy)
        .busy(busy)
        .view(t, press)
        .min_h(touch_height(t, size))
}

// Why: a muted line under a field that names its problem, read out as it
// appears.
pub(super) fn problem_line(t: &Tokens, key: &str, words: String, size: SizeClass) -> El {
    typography::caption(t, size, words.clone())
        .key(format!("{key}-problem"))
        .role("alert")
        .label(words)
        .live_region(LiveRegion::Polite)
}

pub(super) fn section(t: &Tokens, key: &str, title: &str, size: SizeClass) -> El {
    section_with(t, (key, title), size, None)
}

// Why: a section's own action (add, manage) sits at its title's trailing
// edge at its intrinsic width, never as a slab across the form.
pub(super) fn section_with(
    t: &Tokens,
    (key, title): (&str, &str),
    size: SizeClass,
    trailing: Option<El>,
) -> El {
    let heading = row()
        .key(format!("routine-{key}-head"))
        .w_full()
        .gap(t.layout.space.sm)
        .center_y()
        .child(
            typography::item_title(t, size, title.to_owned())
                .key(format!("routine-{key}-title"))
                .role("heading")
                .label(title.to_owned())
                .level(2)
                .grow(1.0)
                .min_w(t.layout.space.none),
        )
        .children(trailing);
    col()
        .key(format!("routine-{key}"))
        .role("group")
        .label(title.to_owned())
        .w_full()
        .gap(t.layout.space.sm)
        .child(heading)
}

fn notice<S: RoutineFormHost>(t: &Tokens, form: &RoutineForm, size: SizeClass) -> Option<El> {
    let l = form.locale;
    let (key, words, retry) = match &form.load {
        FormLoad::Ready => return None,
        FormLoad::Loading => ("routine-loading", say(l, W::Loading).to_owned(), false),
        FormLoad::Offline => ("routine-offline", say(l, W::Offline).to_owned(), false),
        FormLoad::Refused { reason } => (
            "routine-refused",
            one(W::Refused, l, ("reason", reason)),
            true,
        ),
        FormLoad::Failed { cause } => ("routine-failed", one(W::Failed, l, ("cause", cause)), true),
    };
    let line = InlineNotice::new(key, words)
        .size_class(size)
        .build(t)
        .live_region(LiveRegion::Polite);
    if !retry {
        return Some(line);
    }
    let again = button(
        t,
        ("routine-retry", say(l, W::Retry), ButtonKind::Secondary),
        (false, false, size),
        |s: &mut S| dispatch(s, I::Retry),
    );
    Some(
        col()
            .key("routine-notice")
            .w_full()
            .gap(t.layout.space.xs)
            .child(line)
            .child(again),
    )
}

// Why: the whole form at a size class on its own page (title, line,
// gutter and the form measure), its fields scrolling under the header and
// the footer with Save and Cancel held below them, so the window never
// cuts it off; selects and the discard confirm mount in `layer`, which the
// host places at its root.
pub fn routine_form<S: RoutineFormHost>(
    t: &Tokens,
    form: &RoutineForm,
    size: SizeClass,
    layer: &mut Vec<El>,
) -> El {
    let l = form.locale;
    let title = say(
        l,
        if form.mode == FormMode::Edit {
            W::TitleEdit
        } else {
            W::TitleCreate
        },
    );
    let mut fields = col()
        .key("routine-form-fields")
        .w_full()
        .gap(t.layout.space.lg);
    if let Some(line) = notice::<S>(t, form, size) {
        fields = fields.child(line);
    }
    if matches!(
        form.load,
        FormLoad::Refused { .. } | FormLoad::Failed { .. }
    ) {
        return framed::<S>(t, form, size, (title, fields, None));
    }
    footer::discard::<S>(t, form, layer);
    let found = shown(form);
    let fields = fields
        .child(what::what::<S>(t, form, (size, &found), layer))
        .child(when::when::<S>(t, form, size, &found))
        .child(rest::place::<S>(t, form, (size, &found)))
        .child(rest::rows::<S>(t, form, (size, &found)))
        .child(attach::credentials::<S>(t, form, (size, &found)))
        .child(attach::active::<S>(t, form, size));
    let footer = footer::footer::<S>(t, form, size, &found);
    framed::<S>(t, form, size, (title, fields, Some(footer)))
}

// Why: on its own page the form's fields scroll under the title and the
// footer is held below them, outside the scroll. The step under the last
// field is the content's own padding, not the viewport's, so it is part of
// the scrolled extent and the last line scrolls wholly clear of the
// footer's hairline; a line the viewport's edge cuts at rest lies inside the
// edge fade. Under a host's bar, which titles the page and scrolls it, the
// form flows: fields, then footer.
fn framed<S: RoutineFormHost>(
    t: &Tokens,
    form: &RoutineForm,
    size: SizeClass,
    (title, fields, footer): (&str, El, Option<El>),
) -> El {
    let body = col()
        .key(ROUTINE_FORM_KEY)
        .role("form")
        .label(title.to_owned())
        .busy(form.saving)
        .w_full();
    if form.chrome == PageChrome::Host {
        let edge = gutter(t, Place::Centre, size);
        return body
            .px(edge)
            .py(edge)
            .gap(t.layout.space.lg)
            .child(fields)
            .children(footer);
    }
    let scroll = col()
        .key("routine-form-scroll")
        .w_full()
        .grow(1.0)
        .min_h(t.layout.space.none)
        .scroll(ScrollSpec::default())
        .scroll_edge_fade(t.layout.space.lg)
        .child(
            col()
                .key("routine-form-scroll-content")
                .w_full()
                .pb(t.layout.space.lg)
                .child(fields),
        );
    let back = ButtonProps::new("routine-back", say(form.locale, W::Back))
        .kind(ButtonKind::Ghost)
        .glyph(&glyphs::CHEVRON_LEFT)
        .view(t, |s: &mut S| dispatch(s, I::Cancel))
        .min_h(touch_height(t, size))
        .px(t.layout.space.none);
    Page::new(ROUTINE_PAGE_KEY, title.to_owned())
        .description(say(form.locale, W::Description))
        .back(back)
        .measure(Measure::Form)
        .size_class(size)
        .locale(form.locale)
        .scrolls(false)
        .child(
            body.grow(1.0)
                .min_h(t.layout.space.none)
                .child(scroll)
                .children(footer),
        )
        .build(t)
}
