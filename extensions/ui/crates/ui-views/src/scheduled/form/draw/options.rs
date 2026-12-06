//! The routine's options drawn: where it works (the folder on this
//! computer, the repository, ref and size in the cloud), whether it asks
//! first with the warning a "Do not ask" save carries, when it notifies, its
//! connectors and variables, retry, and the check and the event trigger,
//! which this app does not run yet and so says so on the control.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::chip::{Chip, ChipSize};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::notice::InlineNotice;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::typography;

use super::{At, button, field_section, problem_line, problem_text, section};
use crate::scheduled::form::intent::{RoutineFormHost, RoutineFormIntent as I, dispatch};
use crate::scheduled::form::model::{FormLocation, RoutineForm};
use crate::scheduled::form::options::{CloudSize, FolderAsk, Notify, Permission};
use crate::scheduled::form::options_intent::OptionIntent as O;
use crate::scheduled::form::options_validate::OptionField;
use crate::scheduled::form::options_words::OptionWords as Ow;
use crate::scheduled::form::validate::{Found, RoutineFormField, pick};

pub(super) fn ow(locale: Locale, word: Ow) -> &'static str {
    word.text(locale)
}

pub(super) fn send<S: RoutineFormHost>(intent: O) -> impl Fn(&mut S) + 'static {
    move |s: &mut S| dispatch(s, I::Option(intent.clone()))
}

// Why: the problem an option shows now, as a line under it read out as it
// appears.
pub(super) fn problem_under(
    t: &Tokens,
    form: &RoutineForm,
    (found, field, key): (&Found, OptionField, &str),
    size: SizeClass,
) -> Option<El> {
    pick(found, RoutineFormField::Option(field))
        .map(|p| problem_line(t, key, problem_text(form.locale, &p), size))
}

// Why: a choice of a few values as a row of chips, as the place is drawn
// at Compact; the group carries its name for readers.
pub(super) fn segmented<S: RoutineFormHost>(
    t: &Tokens,
    (key, label, size): (&str, &str, SizeClass),
    items: Vec<(String, bool, O)>,
) -> El {
    let mut chips = row()
        .key(format!("{key}-chips"))
        .role("radiogroup")
        .label(label.to_owned())
        .gap(t.layout.space.xs);
    for (i, (word, on, intent)) in items.into_iter().enumerate() {
        chips = chips.child(
            Chip::new(format!("{key}-{i}"), word)
                .size(ChipSize::Md)
                .size_class(size)
                .selected(on)
                .on_press(send::<S>(intent))
                .build(t),
        );
    }
    field_section(t, key.trim_start_matches("routine-"), label).child(chips)
}

fn caption(t: &Tokens, key: &str, words: &str, size: SizeClass) -> El {
    typography::caption(t, size, words.to_owned()).key(key.to_owned())
}

fn folder<S: RoutineFormHost>(t: &Tokens, form: &RoutineForm, at: At<'_>) -> El {
    let (size, found) = at;
    let l = form.locale;
    let o = &form.options;
    let part = field_section(t, "folder", ow(l, Ow::Folder));
    if !form.choices.options.folder {
        return part.child(caption(
            t,
            "routine-folder-withheld",
            ow(l, Ow::FolderWithheld),
            size,
        ));
    }
    let path = o
        .folder
        .clone()
        .unwrap_or_else(|| ow(l, Ow::FolderNone).to_owned());
    let label = if o.folder.is_some() {
        Ow::FolderChange
    } else {
        Ow::FolderChoose
    };
    let busy = o.folder_ask != FolderAsk::Idle;
    let choose = button(
        t,
        ("routine-folder-choose", ow(l, label), ButtonKind::Secondary),
        (form.saving, busy, size),
        send::<S>(O::ChooseFolder),
    );
    part.child(
        row()
            .key("routine-folder-row")
            .w_full()
            .gap(t.layout.space.sm)
            .center_y()
            .child(
                typography::body(t, size, path)
                    .key("routine-folder-path")
                    .grow(1.0)
                    .min_w(t.layout.space.none),
            )
            .child(choose),
    )
    .children(problem_under(
        t,
        form,
        (found, OptionField::Folder, "routine-folder"),
        size,
    ))
}

fn cloud<S: RoutineFormHost>(t: &Tokens, form: &RoutineForm, at: At<'_>) -> El {
    let (size, found) = at;
    let l = form.locale;
    let o = &form.options;
    let repository = TextFieldProps::new("routine-repository", ow(l, Ow::Repository))
        .placeholder(ow(l, Ow::RepositoryPlaceholder))
        .error(
            pick(found, RoutineFormField::Option(OptionField::Repository))
                .map(|p| problem_text(l, &p)),
        )
        .disabled(form.saving)
        .view(t, &o.repository, |s: &mut S| {
            &mut s.routine_form().options.repository
        });
    let branch = TextFieldProps::new("routine-branch", ow(l, Ow::Branch))
        .disabled(form.saving)
        .view(t, &o.branch, |s: &mut S| {
            &mut s.routine_form().options.branch
        });
    let size_items = vec![
        (
            ow(l, Ow::SizeStandard).to_owned(),
            o.size == CloudSize::Standard,
            O::SetSize(CloudSize::Standard),
        ),
        (
            ow(l, Ow::SizeLarge).to_owned(),
            o.size == CloudSize::Large,
            O::SetSize(CloudSize::Large),
        ),
    ];
    let mut sizes = segmented::<S>(t, ("routine-size", ow(l, Ow::Size), size), size_items);
    if !form.choices.options.large {
        sizes = sizes.child(caption(
            t,
            "routine-size-large",
            ow(l, Ow::SizeLargeUnavailable),
            size,
        ));
    }
    col()
        .key("routine-cloud-workspace")
        .w_full()
        .gap(t.layout.space.sm)
        .child(repository)
        .child(branch)
        .child(sizes)
        .children(problem_under(
            t,
            form,
            (found, OptionField::Size, "routine-size"),
            size,
        ))
}

fn asks<S: RoutineFormHost>(t: &Tokens, form: &RoutineForm, size: SizeClass) -> El {
    let l = form.locale;
    let p = form.options.permission;
    let items = vec![
        (
            ow(l, Ow::PermAsk).to_owned(),
            p == Permission::Ask,
            O::SetPermission(Permission::Ask),
        ),
        (
            ow(l, Ow::PermBypass).to_owned(),
            p == Permission::Bypass,
            O::SetPermission(Permission::Bypass),
        ),
    ];
    let mut part = segmented::<S>(
        t,
        ("routine-permissions", ow(l, Ow::Permissions), size),
        items,
    );
    if form.unattended() {
        part = part.child(problem_line(
            t,
            "routine-permissions-warning",
            ow(l, Ow::PermBypassWarning).to_owned(),
            size,
        ));
    }
    part
}

fn notify<S: RoutineFormHost>(t: &Tokens, form: &RoutineForm, size: SizeClass) -> El {
    let l = form.locale;
    let n = form.options.notify;
    let items = [
        (Ow::NotifyEvery, Notify::Every),
        (Ow::NotifyFailures, Notify::Failures),
        (Ow::NotifyNever, Notify::Never),
    ]
    .into_iter()
    .map(|(word, value)| (ow(l, word).to_owned(), n == value, O::SetNotify(value)))
    .collect();
    segmented::<S>(t, ("routine-notify", ow(l, Ow::Notify), size), items)
}

pub(super) fn options<S: RoutineFormHost>(t: &Tokens, form: &RoutineForm, at: At<'_>) -> El {
    let (size, _) = at;
    let l = form.locale;
    let part = section(t, "options", ow(l, Ow::Title), size);
    if !form.choices.options.served {
        return part.child(
            InlineNotice::new("routine-options-withheld", ow(l, Ow::NotServed))
                .size_class(size)
                .build(t),
        );
    }
    let workspace = if form.location == FormLocation::Cloud {
        cloud::<S>(t, form, at)
    } else {
        folder::<S>(t, form, at)
    };
    part.child(field_section(t, "workspace", ow(l, Ow::Workspace)).child(workspace))
        .child(asks::<S>(t, form, size))
        .child(notify::<S>(t, form, size))
        .child(super::rows::connectors::<S>(t, form, at))
        .child(super::rows::variables::<S>(t, form, at))
        .child(super::later::retry::<S>(t, form, at))
        .child(super::later::withheld::<S>(t, form))
        .children(super::backend::fields::<S>(t, form, at))
}
