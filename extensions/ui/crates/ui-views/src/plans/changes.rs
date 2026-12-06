//! The Changes section: each phase's changed files with the lines added
//! and removed, its result's first lines with Show all, and its phase file;
//! a file opened from here is read in the viewer, with Back.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::typography;

use super::look::press;
use super::measure::excerpt_of;
use super::run::{PlanChangedFile, PlanFileView, PlanPhaseChanges};
use super::words::PlanWords as W;
use super::{PlanDetail, PlansPanelIntent as I, PlansPanelModel};
use crate::governance::muted_line;
use crate::transcript::RowRef;

type Send<S> = fn(&mut S, I);

fn counts(file: &PlanChangedFile, l: Locale) -> Option<String> {
    match (file.added, file.removed) {
        (Some(added), Some(removed)) => Some(W::ChangeCounts.say(
            l,
            &[
                ("added", &added.to_string()),
                ("removed", &removed.to_string()),
            ],
        )),
        (Some(added), None) => Some(W::ChangeAdded.say(l, &[("added", &added.to_string())])),
        (None, Some(removed)) => {
            Some(W::ChangeRemoved.say(l, &[("removed", &removed.to_string())]))
        },
        (None, None) => None,
    }
}

fn file_row(t: &Tokens, key: &str, file: &PlanChangedFile, (size, l): (SizeClass, Locale)) -> El {
    let said = counts(file, l);
    let spoken = said
        .as_ref()
        .map_or_else(|| file.path.clone(), |c| format!("{}, {c}", file.path));
    let mut line = row()
        .key(key.to_owned())
        .role("listitem")
        .label(spoken)
        .w_full()
        .gap(t.layout.space.sm)
        .center_y()
        .child(
            typography::mono(t, size, file.path.clone())
                .truncate()
                .grow(1.0)
                .shrink()
                .a11y_hidden(),
        );
    if let Some(said) = said {
        line = line.child(typography::meta(t, size, said).a11y_hidden());
    }
    line
}

fn phase<S: 'static>(
    t: &Tokens,
    changes: &PlanPhaseChanges,
    (size, l, busy): (SizeClass, Locale, bool),
    send: Send<S>,
) -> El {
    let id = changes.id.as_str();
    let heading = W::ChangesPhase.say(
        l,
        &[
            ("phase", changes.number.as_str()),
            ("title", changes.title.as_str()),
        ],
    );
    let mut card = col()
        .key(format!("plan-changes-{id}"))
        .role("listitem")
        .label(heading.clone())
        .w_full()
        .gap(t.layout.space.xs)
        .child(typography::body_strong(t, size, heading).key(format!("plan-changes-{id}-title")));
    card = if changes.files.is_empty() {
        card.child(
            typography::caption(t, size, W::ChangesNone.text(l))
                .key(format!("plan-changes-{id}-none")),
        )
    } else {
        card.child(
            col()
                .key(format!("plan-changes-{id}-files"))
                .role("list")
                .w_full()
                .gap(t.layout.space.xxs)
                .children(changes.files.iter().enumerate().map(|(i, file)| {
                    file_row(t, &format!("plan-changes-{id}-file-{i}"), file, (size, l))
                })),
        )
    };
    let open = |name: &str, word: W, file: &str| {
        press(
            t,
            (
                &format!("plan-changes-{id}-{name}"),
                word.text(l),
                ButtonKind::Ghost,
            ),
            (busy, false),
            size,
            (send, I::View(RowRef(format!("phases/{id}/{file}")))),
        )
    };
    let mut presses = row()
        .w_full()
        .gap(t.layout.space.xs)
        .flex_wrap()
        .justify_end();
    if let Some(body) = &changes.result {
        let excerpt = excerpt_of(body);
        let shown = excerpt
            .short
            .clone()
            .unwrap_or_else(|| excerpt.whole.clone());
        card = card.child(
            typography::body(t, size, shown)
                .key(format!("plan-changes-{id}-excerpt"))
                .wrap(),
        );
        if excerpt.short.is_some() {
            presses = presses.child(open("result", W::ResultOpen, "result.md"));
        }
    }
    card.child(presses.child(open("phase", W::PhaseFile, "phase.md")))
}

fn viewer<S: 'static>(
    t: &Tokens,
    view: &PlanFileView,
    (size, l): (SizeClass, Locale),
    send: Send<S>,
) -> El {
    let body = match view.text.as_deref() {
        None => muted_line(t, "plan-viewer-unreadable", W::ViewUnreadable.text(l), size),
        Some("") => muted_line(t, "plan-viewer-empty", W::ViewEmpty.text(l), size),
        Some(text) => typography::mono(t, size, text.to_owned())
            .key("plan-viewer-text")
            .wrap(),
    };
    col()
        .key("plan-viewer")
        .role("region")
        .label(view.name.0.clone())
        .w_full()
        .gap(t.layout.space.sm)
        .child(
            row()
                .w_full()
                .gap(t.layout.space.sm)
                .center_y()
                .child(
                    typography::mono(t, size, view.name.0.clone())
                        .key("plan-viewer-name")
                        .truncate()
                        .grow(1.0)
                        .shrink(),
                )
                .child(press(
                    t,
                    ("plan-viewer-close", W::ViewClose.text(l), ButtonKind::Ghost),
                    (false, false),
                    size,
                    (send, I::CloseView),
                )),
        )
        .child(body)
}

pub(super) fn changes<S: 'static>(
    t: &Tokens,
    plan: &PlanDetail,
    model: &PlansPanelModel,
    size: SizeClass,
    send: Send<S>,
) -> El {
    let l = model.locale;
    if let Some(view) = &model.viewer {
        return viewer(t, view, (size, l), send);
    }
    let any = plan
        .changes
        .iter()
        .any(|p| !p.files.is_empty() || p.result.is_some());
    if !any {
        return muted_line(t, "plan-changes-empty", W::ChangesEmpty.text(l), size);
    }
    col()
        .key("plan-changes")
        .role("list")
        .label(W::TabChanges.text(l))
        .w_full()
        .gap(t.layout.space.md)
        .children(
            plan.changes
                .iter()
                .map(|p| phase(t, p, (size, l, model.busy), send)),
        )
}
