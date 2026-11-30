//! The picker panel's body in each state: skeleton rows in the list's own
//! geometry while loading; the cause and a retry when the list failed or
//! the connection is down; the policy's refusal; an empty list or an empty
//! search with the next step; and the ranked list, virtual so a long one
//! mounts only what shows, beside a detail column for the active row.

use std::borrow::Cow;
use std::rc::Rc;

use systemprompt_ui_components::layout::hairline;
use systemprompt_ui_components::notice::{Callout, CalloutTone, InlineNotice};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::skeleton::Skeleton;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, ScrollSpec, Tx, col, row, text};
use systemprompt_ui_components::typography::{self, TextRole};

use super::row::{activate, header, option_key, option_row, row_height};
use super::{PickerHost, PickerIntent, PickerItem, PickerKind, PickerList, Ranked, strings};
use crate::transcript::{RowRef, explain};

// Why: how many lines show before the list scrolls, the palette's nine.
pub const VISIBLE: usize = 9;

/// What the parts of the body share: the tokens (owned, since a virtual
/// row is built later than the view that declares it), the picker and the
/// host.
pub struct PickerCtx<S> {
    pub t: Rc<Tokens>,
    pub key: String,
    pub kind: PickerKind,
    pub size: SizeClass,
    pub host: PickerHost<S>,
}

// Why: a choice closes the picker, hands the host the item, and returns
// focus to whatever opened it.
pub fn choose<S>(host: PickerHost<S>, state: &mut S, tx: &mut Tx, id: &str) {
    let opener = (host.state)(state).close();
    (host.send)(state, PickerIntent::Choose(RowRef(id.to_owned())));
    if let Some(key) = opener {
        let ring = tx.focus_visible();
        tx.return_focus(key, ring);
    }
}

pub fn loading<S>(ctx: &PickerCtx<S>) -> El {
    let t = &*ctx.t;
    let s = &t.layout.space;
    let h = row_height(t, ctx.size);
    col()
        .key(format!("{}-loading", ctx.key))
        .role("status")
        .label(strings::loading(ctx.kind))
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
                            strings::loading(ctx.kind),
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
pub fn problem<S: 'static>(ctx: &PickerCtx<S>, list: &PickerList) -> El {
    let t = &*ctx.t;
    let send = ctx.host.send;
    let key = format!("{}-problem", ctx.key);
    let el = match list {
        PickerList::Refused { cause } => Callout::new(
            key,
            CalloutTone::Warning,
            strings::POLICY_TITLE,
            cause.clone(),
        )
        .next_step(strings::NEXT_POLICY)
        .size_class(ctx.size)
        .build(t),
        _ => {
            let words = match list {
                PickerList::Offline => strings::OFFLINE.to_owned(),
                PickerList::Failed { cause } => explain(cause, strings::NEXT_LOAD),
                _ => strings::LIST_FAILED.to_owned(),
            };
            InlineNotice::new(key, words)
                .size_class(ctx.size)
                .action(strings::RETRY, move |s: &mut S| {
                    send(s, PickerIntent::Retry)
                })
                .build(t)
        },
    };
    col()
        .key(format!("{}-state", ctx.key))
        .w_full()
        .padding(t.layout.space.sm)
        .child(el)
}

pub fn empty<S>(ctx: &PickerCtx<S>, query: &str) -> El {
    let t = &*ctx.t;
    // Why: one muted line; an empty list names where to fill it, an empty
    // search only that nothing matched.
    let title = if query.trim().is_empty() {
        let (title, next) = strings::empty(ctx.kind);
        format!("{title}. {next}")
    } else {
        strings::no_match(query)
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

pub fn detail(t: &Tokens, item: &PickerItem, size: SizeClass) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    col()
        .key("picker-detail")
        .role("group")
        .label(strings::DETAILS)
        .w(TextRole::Body.style(t, size).size * DETAIL_EMS)
        .h_full()
        .padding(s.md)
        .gap(s.sm)
        .border_sides([s.none, s.none, s.none, hairline(t)], k.c.border_base)
        .child(
            typography::item_title(t, size, item.label.clone())
                .wrap()
                .w_full(),
        )
        .children(item.facts.iter().map(|f| {
            col()
                .w_full()
                .gap(s.none)
                .child(typography::meta(t, size, f.name.clone()))
                .child(typography::body(t, size, f.value.clone()).wrap().w_full())
        }))
}

// Why: the detail column's width in body-text ems, about 250 points.
pub const DETAIL_EMS: f32 = 18.0;

pub fn list<S: 'static>(
    ctx: &PickerCtx<S>,
    items: &[PickerItem],
    lines: Vec<Ranked>,
    active: usize,
    query: &str,
) -> El {
    let t = ctx.t.clone();
    let s = &t.layout.space;
    let h = row_height(&t, ctx.size);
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
    let (keys_of, key_items, key_name) = (lines.clone(), items.clone(), ctx.key.clone());
    let (host, size, name) = (ctx.host, ctx.size, ctx.key.clone());
    let modal = ctx.kind == PickerKind::Model && !size.is_compact();
    let row_t = t.clone();
    let rows = col()
        .key(format!("{}-rows", ctx.key))
        .role("listbox")
        .label(strings::name(ctx.kind))
        .w_full()
        .growth(crate::look::still_growth(&t))
        .virtual_rows(
            lines.len(),
            h,
            move |_: &S, i| {
                Cow::Owned(match &keys_of[i] {
                    Ranked::Header(group) => format!("{key_name}-group-{group}"),
                    Ranked::Row { item, .. } => option_key(&key_name, &key_items[*item].id),
                })
            },
            move |_: &S, i| match &lines[i] {
                Ranked::Header(group) => {
                    header(&row_t, group, size).key(format!("{name}-group-{group}"))
                },
                Ranked::Row { item, matched } => {
                    let entry = &items[*item];
                    let at = positions[i].unwrap_or_default();
                    let id = entry.id.clone();
                    {
                        let r = option_row(&row_t, entry, matched, size, modal);
                        if at == active { activate(&row_t, r) } else { r }
                    }
                    .key(option_key(&name, &entry.id))
                    .on_press_tx(move |s: &mut S, tx: &mut Tx| choose(host, s, tx, &id))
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
        // Why: the list is whole rows tall, so the cut falls between rows;
        // the fade at that edge says more rows lie beyond it.
        .scroll_edge_fade(s.md)
        .child(rows)
}
