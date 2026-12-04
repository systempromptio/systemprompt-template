//! One scheduled task's page.
//!
//! Back to the list, its name and status chip, Run now, Move to this
//! computer for a task another device runs, Edit and Delete, the
//! enable switch, its facts, its recent runs and the history of its changes.
//! Wide sets the facts beside the activity.

mod activity;
mod bindings;
mod facts;

pub use bindings::scheduled_detail_bindings;
pub use facts::ENABLED_SWITCH_KEY;

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::page::{Place, gutter};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::{glyphs, typography};

use super::list::{blocked, delete_dialog, loading, offline, status_chip};
use super::model::{PageChrome, ScheduledDetail, ScheduledLoad};
use super::strings::{ScheduledWords as W, one, word};
use super::{Dispatch, ScheduledIntent};
use crate::governance::touch_height;

pub const SCHEDULED_DETAIL_KEY: &str = "scheduled-detail";

type Cx = (SizeClass, Locale);

fn button<S: 'static>(
    t: &Tokens,
    (key, words, kind): (&str, W, ButtonKind),
    intent: ScheduledIntent,
    (model, cx): (&ScheduledDetail, Cx),
    send: Dispatch<S>,
) -> El {
    let (size, l) = cx;
    ButtonProps::new(format!("scheduled-{key}"), word(l, words))
        .kind(kind)
        .busy(model.busy && key == "run")
        .view(t, move |s: &mut S| send(s, intent.clone()))
        .min_h(touch_height(t, size))
}

fn header<S: 'static>(t: &Tokens, model: &ScheduledDetail, cx: Cx, send: Dispatch<S>) -> El {
    let (size, l) = cx;
    let r = &model.routine;
    let id = || r.id.clone();
    let at = (model, cx);
    col()
        .key("scheduled-detail-head")
        .w_full()
        .gap(t.layout.space.sm)
        .child(
            row()
                .w_full()
                .gap(t.layout.space.sm)
                .center_y()
                // Why: a host's bar already says the name.
                .children((model.chrome == PageChrome::InPage).then(|| {
                    typography::page_title(t, size, r.name.clone())
                        .key("scheduled-detail-name")
                        .role("heading")
                        .shrink()
                        .truncate()
                }))
                .child(status_chip(t, "scheduled-detail-status".to_owned(), r, cx)),
        )
        .child(
            row()
                .key("scheduled-detail-actions")
                .role("toolbar")
                .label(word(l, W::DetailLabel))
                .w_full()
                .gap(t.layout.space.sm)
                .flex_wrap()
                .child(button(
                    t,
                    ("run", W::RunNow, ButtonKind::Primary),
                    ScheduledIntent::RunNow(id()),
                    at,
                    send,
                ))
                .children(r.elsewhere.then(|| {
                    button(
                        t,
                        ("move-here", W::MoveHere, ButtonKind::Secondary),
                        ScheduledIntent::MoveHere(id()),
                        at,
                        send,
                    )
                }))
                .child(button(
                    t,
                    ("edit", W::Edit, ButtonKind::Secondary),
                    ScheduledIntent::Edit(id()),
                    at,
                    send,
                ))
                .child(button(
                    t,
                    ("delete", W::Delete, ButtonKind::DangerQuiet),
                    ScheduledIntent::AskDelete(id()),
                    at,
                    send,
                )),
        )
        .child(facts::enabled(t, model, cx, send))
}

fn body<S: 'static>(t: &Tokens, model: &ScheduledDetail, cx: Cx, send: Dispatch<S>) -> El {
    let (size, _) = cx;
    if model.load == ScheduledLoad::Loading {
        return loading(t, "scheduled-detail-loading", cx);
    }
    if let Some(blocked) = blocked(t, &model.load, cx, send) {
        return blocked;
    }
    let left = col()
        .key("scheduled-detail-leading")
        .gap(t.layout.space.lg)
        .child(header(t, model, cx, send))
        .child(facts::facts(t, model, cx));
    let right = col()
        .key("scheduled-detail-trailing")
        .gap(t.layout.space.lg)
        .child(activity::runs(t, model, cx, send))
        .child(activity::history(t, model, cx));
    if size == SizeClass::Wide {
        return row()
            .w_full()
            .gap(t.layout.space.lg)
            .child(left.grow(1.0).shrink().min_w(t.layout.space.none))
            .child(right.grow(1.0).shrink().min_w(t.layout.space.none));
    }
    col()
        .w_full()
        .gap(t.layout.space.lg)
        .child(left.w_full())
        .child(right.w_full())
}

pub fn scheduled_detail<S: 'static>(
    t: &Tokens,
    model: &ScheduledDetail,
    size: SizeClass,
    send: Dispatch<S>,
    layer: &mut Vec<El>,
) -> El {
    let l = model.locale;
    let cx = (size, l);
    let s = &t.layout.space;
    let title = one(l, W::DeleteTitle, ("name", &model.routine.name));
    delete_dialog(t, (title, model.confirm, l), size, send, layer);
    // Why: a host's bar holds the way back; the page offers its own
    // only where none does, its chevron on the title's leading edge rather
    // than set in by a button's side padding.
    let back = (model.chrome == PageChrome::InPage).then(|| {
        let back = ButtonProps::new("scheduled-back", word(l, W::Back))
            .kind(ButtonKind::Ghost)
            .glyph(&glyphs::CHEVRON_LEFT)
            .view(t, move |st: &mut S| send(st, ScheduledIntent::Back))
            .min_h(touch_height(t, size))
            .px(s.none);
        row().key("scheduled-back-row").w_full().child(back)
    });
    let edge = gutter(t, Place::Centre, size);
    col()
        .key(SCHEDULED_DETAIL_KEY)
        .role("region")
        .label(word(l, W::DetailLabel))
        .w_full()
        .px(edge)
        .py(edge)
        .gap(s.md)
        .children(back)
        .children(offline(t, &model.load, cx))
        .child(body(t, model, cx, send))
}
