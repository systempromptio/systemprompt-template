//! The routine form drawn: what it does, when and where it runs, its
//! inputs, outputs and credentials, whether it is active, and the footer
//! with Save and Cancel; the discard confirm in the overlay layer.

mod rest;
mod what;
mod when;
mod zone;

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::dialog::{ActionKind, Dialog, DialogAction};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::notice::InlineNotice;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col, row};
use systemprompt_ui_components::typography;

use super::intent::{RoutineFormHost, RoutineFormIntent as I, dispatch};
use super::model::{FormLoad, FormMode, RoutineForm};
use super::schedule::CronFault;
use super::validate::{FormProblem, Found, shown};
use super::words::{RoutineFormWords as W, one};
use crate::governance::touch_height;

pub const ROUTINE_FORM_KEY: &str = "routine-form";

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
    col()
        .key(format!("routine-{key}"))
        .role("group")
        .label(title.to_owned())
        .w_full()
        .gap(t.layout.space.sm)
        .child(
            typography::item_title(t, size, title.to_owned())
                .key(format!("routine-{key}-title"))
                .role("heading")
                .label(title.to_owned())
                .level(2),
        )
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

fn footer<S: RoutineFormHost>(
    t: &Tokens,
    form: &RoutineForm,
    size: SizeClass,
    found: &Found,
) -> El {
    let l = form.locale;
    let mut lines = col()
        .key("routine-footer-lines")
        .grow(1.0)
        .gap(t.layout.space.xs);
    if form.attempted && !found.is_empty() {
        lines = lines.child(problem_line(
            t,
            "routine-attention",
            say(l, W::Attention).to_owned(),
            size,
        ));
    }
    if let Some(cause) = &form.fault {
        lines = lines.child(problem_line(
            t,
            "routine-fault",
            one(W::SaveFailed, l, ("cause", cause)),
            size,
        ));
    }
    if form.dirty() {
        lines = lines.child(typography::caption(t, size, say(l, W::Dirty)).key("routine-dirty"));
    }
    let save_label = if form.saving { W::Saving } else { W::Save };
    let cancel = button(
        t,
        ("routine-cancel", say(l, W::Cancel), ButtonKind::Ghost),
        (form.saving, false, size),
        |s: &mut S| dispatch(s, I::Cancel),
    );
    let save = button(
        t,
        ("routine-save", say(l, save_label), ButtonKind::Primary),
        (!form.can_save(), form.saving, size),
        |s: &mut S| dispatch(s, I::Save),
    );
    let buttons = row()
        .key("routine-actions")
        .gap(t.layout.space.sm)
        .justify_end()
        .child(cancel)
        .child(save);
    let bar = if size.is_compact() {
        col()
    } else {
        row().center_y()
    };
    bar.key("routine-footer")
        .w_full()
        .gap(t.layout.space.sm)
        .child(lines)
        .child(buttons)
}

fn discard<S: RoutineFormHost>(t: &Tokens, form: &RoutineForm, layer: &mut Vec<El>) {
    let l = form.locale;
    Dialog::new("routine-discard", say(l, W::DiscardTitle))
        .open(form.discard_open)
        .description(say(l, W::DiscardText))
        .on_close(|s: &mut S| dispatch(s, I::KeepEditing))
        .action(
            DialogAction::new("routine-discard-keep", say(l, W::DiscardKeep))
                .on_press(|s: &mut S| dispatch(s, I::KeepEditing)),
        )
        .action(
            DialogAction::new("routine-discard-confirm", say(l, W::DiscardConfirm))
                .kind(ActionKind::Danger)
                .on_press(|s: &mut S| dispatch(s, I::ConfirmDiscard)),
        )
        .build(t, layer);
}

// Why: the whole form at a size class; selects and the discard confirm
// mount in `layer`, which the host places at its root.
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
    let mut body = col()
        .key(ROUTINE_FORM_KEY)
        .role("form")
        .label(title)
        .busy(form.saving)
        .w_full()
        .gap(t.layout.space.md)
        .child(
            typography::section_title(t, size, title)
                .key("routine-form-title")
                .role("heading")
                .label(title)
                .level(1),
        )
        .child(
            typography::caption(t, size, say(l, W::Description))
                .key("routine-form-description")
                .wrap()
                .w_full(),
        );
    if let Some(line) = notice::<S>(t, form, size) {
        body = body.child(line);
    }
    if matches!(
        form.load,
        FormLoad::Refused { .. } | FormLoad::Failed { .. }
    ) {
        return body;
    }
    discard::<S>(t, form, layer);
    let found = shown(form);
    body.child(what::what::<S>(t, form, (size, &found), layer))
        .child(when::when::<S>(t, form, size, &found))
        .child(rest::place::<S>(t, form, (size, &found)))
        .child(rest::rows::<S>(t, form, (size, &found)))
        .child(rest::credentials::<S>(t, form, (size, &found)))
        .child(rest::active::<S>(t, form, size))
        .child(footer::<S>(t, form, size, &found))
}
