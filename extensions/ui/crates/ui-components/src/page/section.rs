//! The body's unit: a section card holding one group's rows, hairlines
//! between them and none at the card's edges, and the two row anatomies a
//! card holds most: a setting (its label, help under it, the control at the
//! trailing edge) and a fact (a name and its value, which shrinks and
//! wraps, inside a word when it must, rather than run past a narrow pane).

use crate::card::Card;
use crate::layout::edge_rule;
use crate::size_class::SizeClass;
use crate::theme::Tokens;
use crate::theme::rune::{El, col, row};
use crate::typography;

#[must_use]
pub fn divided(t: &Tokens, key: &str, rows: Vec<El>) -> Vec<El> {
    let mut out = Vec::with_capacity(rows.len() * 2);
    for (i, r) in rows.into_iter().enumerate() {
        if i > 0 {
            out.push(edge_rule(t, format!("{key}-rule-{i}")));
        }
        out.push(r);
    }
    out
}

// Why: the keys match the settings cards' (`group-<key>`, its rows column
// and `<key>-rule-<i>`), so a page moving onto the scaffold keeps every key
// its tests and host address.
#[must_use]
pub fn section_card(
    t: &Tokens,
    key: &str,
    (title, description): (Option<&str>, Option<&str>),
    rows: Vec<El>,
) -> El {
    let mut card = Card::new(format!("group-{key}"));
    if let Some(title) = title {
        card = card.title(title.to_owned(), None);
    }
    if let Some(description) = description {
        card = card.description(description.to_owned());
    }
    card.child(
        col()
            .key(format!("group-{key}-rows"))
            .w_full()
            .children(divided(t, key, rows)),
    )
    .build(t)
}

#[must_use]
pub fn form_row(
    t: &Tokens,
    size: SizeClass,
    (key, label, help): (&str, &str, Option<&str>),
    control: El,
) -> El {
    let s = &t.layout.space;
    let words = col()
        .key(format!("{key}-words"))
        .grow(1.0)
        .min_w(s.none)
        .gap(s.xxs)
        .child(
            typography::body(t, size, label)
                .key(format!("{key}-label"))
                .wrap(),
        )
        .children(help.map(|help| {
            typography::meta(t, size, help)
                .key(format!("{key}-help"))
                .w_full()
                .wrap()
        }));
    row()
        .key(key.to_owned())
        .role("group")
        .label(label.to_owned())
        .w_full()
        .min_h(size.row_height(t))
        .py(s.xs)
        .gap(s.md)
        .center_y()
        .child(words)
        .child(
            row()
                .key(format!("{key}-control"))
                .center_y()
                .child(control),
        )
}

#[must_use]
pub fn fact_row(t: &Tokens, size: SizeClass, key: &str, (name, value): (&str, &str)) -> El {
    let s = &t.layout.space;
    row()
        .key(key.to_owned())
        .w_full()
        .min_h(size.row_height(t))
        .py(s.xs)
        .gap(s.md)
        .center_y()
        .child(
            typography::meta(t, size, name)
                .key(format!("{key}-name"))
                .grow(1.0)
                .min_w(s.none)
                .wrap(),
        )
        .child(
            typography::body(t, size, value)
                .key(format!("{key}-value"))
                .shrink()
                .min_w(s.none)
                .wrap_anywhere(),
        )
}
