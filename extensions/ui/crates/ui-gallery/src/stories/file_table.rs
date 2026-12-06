//! The table view as a Drive listing: a type glyph, a name and a type tag in
//! one cell, the faces a file is shared with, its size and a trailing menu,
//! with a selection column, a selected row, a sorted header and the compact
//! layout.

use systemprompt_ui_components::avatar::Avatar;
use systemprompt_ui_components::glyphs;
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::table::{
    Cell, ColumnPriority, ColumnWidth, SortDirection, TableView, ViewColumn, ViewRow,
};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Icon, el, icon, row, text};
use systemprompt_ui_components::typography::TextRole;

use crate::story::{Gallery, Story, ignore, page};

type Faces = &'static [(&'static str, &'static str)];

const FILES: [(&str, &str, &str, Faces, &str); 4] = [
    (
        "plan",
        "Launch plan",
        "Doc",
        &[("ada", "Ada Okafor"), ("lena", "Lena Fischer")],
        "24 KB",
    ),
    (
        "budget",
        "Budget 2027",
        "Sheet",
        &[("kenji", "Kenji Sato")],
        "88 KB",
    ),
    (
        "deck",
        "Partner deck",
        "Slides",
        &[
            ("sofia", "Sofia Reyes"),
            ("omar", "Omar Haddad"),
            ("ada", "Ada Okafor"),
        ],
        "1.2 MB",
    ),
    ("notes", "Meeting notes", "Doc", &[], "6 KB"),
];

fn glyph(kind: &str) -> &'static Icon {
    match kind {
        "Sheet" => &glyphs::SHEET,
        "Slides" => &glyphs::DECK,
        _ => &glyphs::DETAILS,
    }
}

fn name(t: &Tokens, id: &str, title: &str, kind: &str) -> El {
    let s = &t.layout.space;
    row()
        .key(format!("name-{id}"))
        .gap(s.sm)
        .center_y()
        .min_w(s.none)
        .child(icon(glyph(kind), t.icons.md).color(t.kit.c.text_muted))
        .child(
            text(title)
                .font(TextRole::Body.style(t, SizeClass::Regular))
                .color(t.kit.c.text_base)
                .truncate(),
        )
        .child(
            text(kind)
                .font(TextRole::Meta.style(t, SizeClass::Regular))
                .color(t.kit.c.text_muted)
                .px(s.xs)
                .radius(t.layout.control_radius)
                .fill(t.kit.c.layer_02),
        )
}

fn faces(t: &Tokens, id: &str, people: &[(&str, &str)]) -> El {
    let side = Avatar::default_side(t);
    people.iter().fold(
        row().key(format!("faces-{id}")).gap(t.layout.space.xxs),
        |line, (who, full)| {
            line.child(
                el().key(format!("face-{id}-{who}"))
                    .label(*full)
                    .child(Avatar::new(*who, *full).side(side).build(t)),
            )
        },
    )
}

fn menu(t: &Tokens, id: &str) -> El {
    IconButtonProps::new(format!("menu-{id}"), &glyphs::MORE, "More actions")
        .kind(IconButtonKind::Ghost)
        .view(t, ignore)
}

fn listing(t: &Tokens, class: SizeClass, selected: Option<&str>) -> El {
    let s = &t.layout.space;
    let columns = vec![
        ViewColumn::new("name", "Name", ColumnWidth::Flex(1.0))
            .sorted(Some(SortDirection::Ascending)),
        ViewColumn::new("shared", "Shared with", ColumnWidth::Fixed(s.xxl * 3.0))
            .priority(ColumnPriority::Secondary),
        ViewColumn::new("size", "Size", ColumnWidth::Fixed(s.xxl * 2.0))
            .numeric()
            .sortable()
            .priority(ColumnPriority::Secondary),
        ViewColumn::new("menu", "Actions", ColumnWidth::Fixed(class.hit_target(t))),
    ];
    let rows = FILES
        .iter()
        .map(|(id, title, kind, people, size)| {
            ViewRow::new(*id, *title)
                .selected(selected == Some(*id))
                .cell(Cell::element(
                    format!("{title}, {kind}"),
                    name(t, id, title, kind),
                ))
                .cell(Cell::element(
                    people
                        .iter()
                        .map(|(_, n)| *n)
                        .collect::<Vec<_>>()
                        .join(", "),
                    faces(t, id, people),
                ))
                .cell(*size)
                .cell(Cell::element("More actions", menu(t, id)))
        })
        .collect();
    page(
        t,
        TableView::new("files", "Files")
            .columns(columns)
            .rows(rows)
            .size_class(class)
            .on_select(|_: &mut Gallery, _: &str| {})
            .on_select_all(ignore)
            .on_activate(|_: &mut Gallery, _: &str| {})
            .on_sort(|_: &mut Gallery, _: &str| {})
            .build(t),
    )
}

pub(super) const STORIES: &[Story] = &[
    story!(
        "file_table/list",
        "File table",
        "files",
        "A Drive listing with a selection column, a sorted name column, faces, sizes and a menu per row.",
        |t, _| listing(t, SizeClass::Regular, None)
    ),
    story!(
        "file_table/selected",
        "File table, a row selected",
        "files",
        "The budget row selected: its checkbox ticked and the row in the theme's selection fill.",
        |t, _| listing(t, SizeClass::Regular, Some("budget"))
    ),
    compact_story!(
        "file_table/compact",
        "File table, compact",
        "files",
        "The narrow layout: the secondary columns dropped, rows at the touch target.",
        |t, _| listing(t, SizeClass::Compact, Some("plan"))
    ),
];
