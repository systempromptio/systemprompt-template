//! A list a person works in. A tick is an edit of its own, drawn at once.
//!
//! Each item has its tick when the list tracks done, its Edit and Remove, an
//! item in edit as a field in its row (Enter saves, Escape cancels), and a
//! field with Add item at the foot.

use systemprompt_ui_components::checkbox::CheckboxProps;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Key, KeyEvent, TextEdit, Tx, col, row};
use systemprompt_ui_components::typography;
use systemprompt_ui_sections::artifact::{
    Artifact, ArtifactIntent, ArtifactListItem, ArtifactSay, EditOp, EditTarget,
};

use systemprompt_ui_sections::row::RowRef;

use super::body::button;
use super::host::{ArtifactEdits, InlineHost};
use super::keys::{input_key, item_key, part_key, remove_item_key, tick_key};
use super::look_key;
use super::strings::InlineWords as W;

pub(super) fn list<S: 'static>(
    t: &Tokens,
    at: (Locale, SizeClass),
    (art, base, edits): (&Artifact, &str, &ArtifactEdits),
    items: &[ArtifactListItem],
    host: InlineHost<S>,
) -> El {
    let (locale, size) = at;
    let s = &t.layout.space;
    let mut out = col()
        .key(part_key(base, "body"))
        .role("list")
        .label(art.title.clone())
        .w_full()
        .gap(s.xxs);
    if items.is_empty() {
        out = out.child(typography::meta(t, size, ArtifactSay::Empty.text(locale)));
    }
    for (i, item) in items.iter().enumerate() {
        out = out.child(entry(t, at, (art, base, edits), (i, item), host));
    }
    out.child(add(t, at, (art, base, edits), host))
}

fn tick_box<S: 'static>(
    t: &Tokens,
    size: SizeClass,
    (art, base): (&Artifact, &str),
    (i, item, done): (usize, &ArtifactListItem, bool),
    host: InlineHost<S>,
) -> El {
    let id = art.id.clone();
    CheckboxProps::new(tick_key(base, i), item.title.clone(), done)
        .view(t, move |state: &mut S| {
            let op = EditOp::Tick {
                index: i,
                done: !done,
            };
            host.go(state, ArtifactIntent::Edit { id: id.clone(), op });
        })
        .min_h(crate::look::hit(t, size))
        .min_w(crate::look::hit(t, size))
}

fn remove_button<S: 'static>(
    t: &Tokens,
    (locale, size): (Locale, SizeClass),
    (art, base): (&Artifact, &str),
    i: usize,
    host: InlineHost<S>,
) -> El {
    let id = art.id.clone();
    button(
        t,
        size,
        (
            remove_item_key(base, i),
            ArtifactSay::RemoveItem.text(locale),
        ),
        true,
        move |state: &mut S| {
            let op = EditOp::RemoveItem { index: i };
            host.go(state, ArtifactIntent::Edit { id: id.clone(), op });
        },
    )
}

fn entry<S: 'static>(
    t: &Tokens,
    (locale, size): (Locale, SizeClass),
    (art, base, edits): (&Artifact, &str, &ArtifactEdits),
    (i, item): (usize, &ArtifactListItem),
    host: InlineHost<S>,
) -> El {
    let s = &t.layout.space;
    let key = item_key(base, i);
    let open = art.look.edit.open == Some(EditTarget::Item { index: i });
    let mut line = row().w_full().gap(s.sm).center_y();
    if let Some(done) = item.done {
        line = line.child(tick_box(t, size, (art, base), (i, item, done), host));
    } else if !open {
        line = line.child(
            typography::body(t, size, item.title.clone())
                .wrap()
                .grow(1.0)
                .shrink()
                .min_w(s.none),
        );
    }
    let slot = look_key(&art.id, &format!("item-{i}"));
    let remove = remove_button(t, (locale, size), (art, base), i, host);
    if open {
        let field = field(t, locale, (art, &key, edits), (&slot, &item.title), host);
        let id = art.id.clone();
        let cancel = button(
            t,
            size,
            (format!("{key}-cancel"), ArtifactSay::Cancel.text(locale)),
            true,
            move |state: &mut S| host.go(state, ArtifactIntent::CancelEdit(id.clone())),
        );
        let controls = row().gap(s.xxs).child(cancel).child(remove);
        let body = if size == SizeClass::Compact {
            col()
                .w_full()
                .gap(s.xs)
                .child(line)
                .child(field)
                .child(controls)
        } else {
            line.child(field).child(controls)
        };
        return body.key(key);
    }
    let (id, seed, heard) = (art.id.clone(), item.title.clone(), slot);
    let rename = button(
        t,
        size,
        (format!("{key}-edit"), ArtifactSay::Edit.text(locale)),
        true,
        move |state: &mut S| {
            *host.edit(state, &heard) = TextEdit::new(seed.clone());
            let target = EditTarget::Item { index: i };
            host.go(
                state,
                ArtifactIntent::BeginEdit {
                    id: id.clone(),
                    target,
                },
            );
        },
    );
    let mut out = col()
        .key(key)
        .w_full()
        .gap(s.xxs)
        .child(line.child(row().gap(s.xxs).child(rename).child(remove)));
    if let Some(detail) = &item.note {
        out = out.child(typography::meta(t, size, detail.clone()));
    }
    out
}

// Why: Enter saves the item's new title, Escape puts the row back.
fn field<S: 'static>(
    t: &Tokens,
    locale: Locale,
    (art, key, edits): (&Artifact, &str, &ArtifactEdits),
    (slot, title): (&str, &str),
    host: InlineHost<S>,
) -> El {
    let i = match art.look.edit.open {
        Some(EditTarget::Item { index }) => index,
        _ => 0,
    };
    let edit = edits
        .get(slot)
        .cloned()
        .unwrap_or_else(|| TextEdit::new(title.to_owned()));
    let (lens, heard) = (slot.to_owned(), slot.to_owned());
    let (id, again) = (art.id.clone(), art.id.clone());
    TextFieldProps::new(format!("{key}-field"), W::ItemField.text(locale))
        .labelless()
        .autofocus()
        .input_key(input_key(key))
        .view_with(
            t,
            &edit,
            move |state: &mut S| host.edit(state, &lens),
            move |input| {
                input
                    .on_submit(move |state: &mut S, _| {
                        let title = host.text(state, &heard);
                        let op = EditOp::RenameItem { index: i, title };
                        host.go(state, ArtifactIntent::Edit { id: id.clone(), op });
                    })
                    .on_key(move |state: &mut S, ev: &KeyEvent, _: &mut Tx| {
                        if ev.key != Key::Escape {
                            return false;
                        }
                        host.go(state, ArtifactIntent::CancelEdit(again.clone()));
                        true
                    })
            },
        )
}

fn add<S: 'static>(
    t: &Tokens,
    (locale, size): (Locale, SizeClass),
    (art, base, edits): (&Artifact, &str, &ArtifactEdits),
    host: InlineHost<S>,
) -> El {
    let s = &t.layout.space;
    let slot = look_key(&art.id, "new-item");
    let edit = edits.get(&slot).cloned().unwrap_or_default();
    let key = part_key(base, "add-item");
    let commit = move |state: &mut S, slot: &str, id: &RowRef| {
        let title = host.text(state, slot).trim().to_owned();
        if title.is_empty() {
            return;
        }
        *host.edit(state, slot) = TextEdit::default();
        let op = EditOp::AddItem { title };
        host.go(state, ArtifactIntent::Edit { id: id.clone(), op });
    };
    let (lens, heard, id) = (slot.clone(), slot.clone(), art.id.clone());
    let field = TextFieldProps::new(format!("{key}-field"), W::NewItem.text(locale))
        .labelless()
        .placeholder(W::NewItem.text(locale))
        .view_with(
            t,
            &edit,
            move |state: &mut S| host.edit(state, &lens),
            move |input| input.on_submit(move |state: &mut S, _| commit(state, &heard, &id)),
        );
    let (heard, id) = (slot, art.id.clone());
    let press = button(
        t,
        size,
        (key, ArtifactSay::AddItem.text(locale)),
        true,
        move |state: &mut S| commit(state, &heard, &id),
    );
    row()
        .key(part_key(base, "add-item-row"))
        .w_full()
        .gap(s.xs)
        .center_y()
        .child(field.grow(1.0).shrink().min_w(s.none))
        .child(press)
}
