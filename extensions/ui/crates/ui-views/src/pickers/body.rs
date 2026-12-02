//! The picker panel's body in each state: skeleton rows in the list's own
//! geometry while loading; the cause and a retry when the list failed or
//! the connection is down; the policy's refusal; an empty list or an empty
//! search with the next step; and the ranked list, virtual so a long one
//! mounts only what shows, with overlay scroll bars and a fade at the edge
//! it scrolls past.

use std::borrow::Cow;
use std::rc::Rc;

use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::notice::{Callout, CalloutTone, InlineNotice};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::skeleton::Skeleton;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, ScrollSpec, Tx, col, row, text};
use systemprompt_ui_components::theme::rune_kit::{ScrollBar, ScrollBarStyle};
use systemprompt_ui_components::typography::TextRole;

use super::row::{activate, header, line_height, option_key, option_row};
use super::strings::{self, PickWords};
use super::{PickerHost, PickerIntent, PickerItem, PickerKind, PickerList, Ranked};
use crate::transcript::{RowRef, explain};

// Why: how many lines show before the list scrolls, the palette's nine.
pub(crate) const VISIBLE: usize = 9;

pub(crate) struct PickerCtx<S> {
    pub t: Rc<Tokens>,
    pub key: String,
    pub kind: PickerKind,
    pub size: SizeClass,
    pub modal: bool,
    pub host: PickerHost<S>,
    pub locale: Locale,
}

// Why: a choice closes the picker, hands the host the item, and returns
// focus to whatever opened it.
pub(crate) fn choose<S>(host: PickerHost<S>, state: &mut S, tx: &mut Tx, id: RowRef) {
    let opener = (host.state)(state).close();
    (host.send)(state, PickerIntent::Choose(id));
    if let Some(key) = opener {
        let ring = tx.focus_visible();
        tx.return_focus(key, ring);
    }
}

pub(crate) fn loading<S>(ctx: &PickerCtx<S>) -> El {
    let t = &*ctx.t;
    let s = &t.layout.space;
    let h = line_height(t, ctx.size, ctx.modal);
    col()
        .key(format!("{}-loading", ctx.key))
        .role("status")
        .label(strings::loading(ctx.locale, ctx.kind))
        .busy(true)
        .w_full()
        .h(h * VISIBLE as f32)
        .px(s.xs)
        .children((0..VISIBLE).map(|i| {
            // Why: bars of uneven length read as rows of text, not as rules.
            let share = if i % 3 == 1 { SHORT } else { LONG };
            row()
                .w_full()
                .h(h)
                .px(s.sm)
                .center_y()
                .child(
                    col().grow(share).child(
                        Skeleton::new(
                            format!("{}-skeleton-{i}", ctx.key),
                            strings::loading(ctx.locale, ctx.kind),
                        )
                        .over(systemprompt_ui_components::surface::fill(
                            t,
                            systemprompt_ui_components::surface::Elevation::Overlay,
                        ))
                        .build(t),
                    ),
                )
                .child(row().grow(1.0))
        }))
}

// Why: a placeholder bar's grow factor against the empty remainder's one:
// two thirds of the row for most, two fifths for every third.
const LONG: f32 = 2.0;
const SHORT: f32 = 0.67;

// Why: a list that failed or cannot load offline is one muted line with a
// retry inside the panel (the frame's strip speaks for the connection); a
// refusal blocks the choice, so it is a callout with its cause and next
// step and nothing to retry.
pub(crate) fn problem<S: 'static>(ctx: &PickerCtx<S>, list: &PickerList) -> El {
    let t = &*ctx.t;
    let send = ctx.host.send;
    let l = ctx.locale;
    let key = format!("{}-problem", ctx.key);
    let el = if let PickerList::Refused { cause } = list {
        Callout::new(
            key,
            CalloutTone::Warning,
            PickWords::PolicyTitle.text(l),
            cause.clone(),
        )
        .next_step(PickWords::NextPolicy.text(l))
        .size_class(ctx.size)
        .build(t)
    } else {
        let words = match list {
            PickerList::Offline => PickWords::Offline.text(l).to_owned(),
            PickerList::Failed { cause } => explain(cause, PickWords::NextLoad.text(l)),
            _ => PickWords::ListFailed.text(l).to_owned(),
        };
        InlineNotice::new(key, words)
            .size_class(ctx.size)
            .action(PickWords::Retry.text(l), move |s: &mut S| {
                send(s, PickerIntent::Retry);
            })
            .build(t)
    };
    col()
        .key(format!("{}-state", ctx.key))
        .w_full()
        .padding(t.layout.space.sm)
        .child(el)
}

pub(crate) fn empty<S>(ctx: &PickerCtx<S>, query: &str) -> El {
    let t = &*ctx.t;
    // Why: one muted line; an empty list names where to fill it, an empty
    // search only that nothing matched.
    let title = if query.trim().is_empty() {
        strings::empty(ctx.locale, ctx.kind)
    } else {
        strings::no_match(ctx.locale, query)
    };
    text(title.clone())
        .key(format!("{}-empty", ctx.key))
        .role("status")
        .label(title)
        .font(TextRole::Meta.style(t, ctx.size))
        .color(t.kit.c.text_muted)
        .w_full()
        .padding(t.layout.space.sm)
        .wrap()
}

pub(crate) fn list<S: 'static>(
    ctx: &PickerCtx<S>,
    items: &[PickerItem],
    lines: Vec<Ranked>,
    active: usize,
    query: &str,
) -> El {
    let t = Rc::clone(&ctx.t);
    let s = &t.layout.space;
    let h = line_height(&t, ctx.size, ctx.modal);
    let shown = lines.len().min(VISIBLE);
    let items: Rc<Vec<PickerItem>> = Rc::new(items.to_vec());
    let positions: Rc<Vec<Option<usize>>> = Rc::new(
        lines
            .iter()
            .scan(0, |next, l| {
                Some(match l {
                    Ranked::Row { .. } => {
                        *next += 1;
                        Some(*next - 1)
                    },
                    Ranked::Header(_) => None,
                })
            })
            .collect(),
    );
    let lines = Rc::new(lines);
    let (keys_of, key_items, key_name) = (Rc::clone(&lines), Rc::clone(&items), ctx.key.clone());
    let (host, size, name) = (ctx.host, ctx.size, ctx.key.clone());
    let (modal, lang) = (ctx.modal, ctx.locale);
    let row_t = Rc::clone(&t);
    let rows = col()
        .key(format!("{}-rows", ctx.key))
        .role("listbox")
        .label(strings::name(ctx.locale, ctx.kind))
        .w_full()
        .growth(crate::look::still_growth(&t))
        .virtual_rows(
            lines.len(),
            h,
            move |_: &S, i| {
                Cow::Owned(match &keys_of[i] {
                    Ranked::Header(group) => format!("{key_name}-group-{group}"),
                    Ranked::Row { item, .. } => option_key(&key_name, key_items[*item].id.as_str()),
                })
            },
            move |_: &S, i| match &lines[i] {
                Ranked::Header(group) => {
                    header(&row_t, group, size, modal).key(format!("{name}-group-{group}"))
                },
                Ranked::Row { item, matched } => {
                    let entry = &items[*item];
                    let at = positions[i].unwrap_or_default();
                    let id = entry.id.clone();
                    {
                        let r = option_row((&row_t, lang), entry, matched, size, modal);
                        if at == active { activate(&row_t, r) } else { r }
                    }
                    .key(option_key(&name, entry.id.as_str()))
                    .on_press_tx(move |s: &mut S, tx: &mut Tx| choose(host, s, tx, id.clone()))
                },
            },
        )
        .virtual_rows_version((query.to_owned(), active));
    col()
        .key(format!("{}-results", ctx.key))
        .w_full()
        .h(h * shown as f32)
        .px(s.xs)
        .scroll(ScrollSpec::default())
        // Why: the bar wraps the viewport in an area, so the rows go in first
        // or they land beside the viewport and the virtual stack finds none.
        .child(rows)
        // Why: the list is whole rows tall, so the cut falls between rows;
        // the fade at the edge it scrolls past and the overlay bar say more
        // rows lie beyond it.
        .scroll_edge_fade(s.lg)
        .scroll_bar_styled(ScrollBarStyle::native(
            t.colors.scrollbar_thumb,
            t.colors.scrollbar_thumb_hover,
        ))
}
