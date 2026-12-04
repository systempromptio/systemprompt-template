//! The browser's list: one table row per document or folder under a header
//! of sortable columns (the selection, the name with its glyph and type, the
//! owner, who is editing now while anyone is, when it changed, and its menu
//! under no title). The name is a link that opens its row; a press elsewhere
//! selects it, a double press or Enter opens it, and a narrow pane keeps the
//! name and the menu. A row being renamed draws its name's field in the
//! name's place.

use systemprompt_ui_components::avatar::Avatar;
use systemprompt_ui_components::chip::{Chip, ChipSize};
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::table::{
    Cell, ColumnPriority, ColumnWidth, SortDirection, TableView, ViewColumn, ViewRow,
};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, icon, row};
use systemprompt_ui_components::typography::{body, caption};

use super::edits::rename;
use super::items::{access, glyph, item_key, owner_name, type_word};
use super::menus::row_menu;
use super::model::{BrowserItem, BrowserPage, BrowserSort};
use super::model_edits::Editing;
use super::strings::BrowserWords as W;
use super::{BrowserHost, BrowserInput, BrowserIntent};
use crate::drive::ago_words;
use crate::transcript::RowRef;

pub(super) const ITEMS_KEY: &str = "browser-items";

// Why: the name takes most of the row, as in the web Drive's list; the
// three facts share the rest evenly.
const NAME_SHARE: f32 = 3.0;
const FACT_SHARE: f32 = 1.0;

const COL_NAME: &str = "name";
const COL_UPDATED: &str = "updated";
const COL_EDITING: &str = "editing";

fn columns(t: &Tokens, page: &BrowserPage, size: SizeClass) -> Vec<ViewColumn> {
    let l = page.locale;
    let dir = if page.descending {
        SortDirection::Descending
    } else {
        SortDirection::Ascending
    };
    let by = |sort: BrowserSort| (page.sort == sort).then_some(dir);
    let mut columns = vec![
        ViewColumn::new(COL_NAME, W::ColName.text(l), ColumnWidth::Flex(NAME_SHARE))
            .sorted(by(BrowserSort::Name)),
        ViewColumn::new("owner", W::ColOwner.text(l), ColumnWidth::Flex(FACT_SHARE))
            .priority(ColumnPriority::Secondary),
    ];
    if editing_shown(page) {
        columns.push(
            ViewColumn::new(
                COL_EDITING,
                W::ColEditing.text(l),
                ColumnWidth::Flex(FACT_SHARE),
            )
            .priority(ColumnPriority::Secondary),
        );
    }
    columns.extend([
        ViewColumn::new(
            COL_UPDATED,
            W::ColUpdated.text(l),
            ColumnWidth::Flex(FACT_SHARE),
        )
        .priority(ColumnPriority::Secondary)
        .sorted(by(BrowserSort::Updated)),
        // Why: the menu column is one button wide and needs no title; a
        // title there was cut to its first letter.
        ViewColumn::new(
            "more",
            String::new(),
            ColumnWidth::Fixed(size.hit_target(t)),
        ),
    ]);
    columns
}

// Why: who is editing now is drawn only while some row shown has an editor;
// a column empty on every row is left out.
fn editing_shown(page: &BrowserPage) -> bool {
    page.items.iter().any(|item| !item.editors.is_empty())
}

fn name_cell<S: 'static>(
    t: &Tokens,
    page: &BrowserPage,
    item: &BrowserItem,
    (input, host): (&BrowserInput<'_>, BrowserHost<S>),
    size: SizeClass,
) -> Cell {
    let l = page.locale;
    let key = item_key(item.id.as_str());
    if page.editing == Editing::Rename(item.id.clone()) {
        let said = W::RenameField.say(l, &[("name", &item.name)]);
        return Cell::element(said, rename(t, page, item, (input, host), size));
    }
    let send = host.send;
    let open = item.id.clone();
    let mut line = row()
        .key(key.clone())
        .grow(1.0)
        .shrink()
        .min_w(t.layout.space.none)
        .gap(t.layout.space.sm)
        .center_y()
        .child(
            icon(glyph(item.kind), t.icons.md)
                .color(t.kit.c.icon_muted)
                .a11y_hidden(),
        )
        .child(
            body(t, size, item.name.clone())
                .key(format!("{key}-name"))
                .truncate()
                .shrink()
                .a11y_hidden()
                .on_press(move |s: &mut S| send(s, BrowserIntent::Open(open.clone()))),
        );
    if !size.is_compact() {
        line = line.child(
            Chip::new(format!("{key}-type"), type_word(item.kind).text(l))
                .size(ChipSize::Sm)
                .build(t)
                .a11y_hidden(),
        );
    }
    line = line.children(access(t, item, size, l));
    let said = format!("{}, {}", item.name, super::items::described(item, l));
    Cell::element(said, line)
}

fn owner_cell(t: &Tokens, page: &BrowserPage, item: &BrowserItem, size: SizeClass) -> Cell {
    let key = format!("{}-owner", item_key(item.id.as_str()));
    owner_name(item, page.locale).map_or_else(
        || Cell::element(String::new(), row()),
        |name| {
            let said = W::OwnedBy.say(page.locale, &[("name", &name)]);
            Cell::element(
                said,
                caption(t, size, name).key(key).truncate().a11y_hidden(),
            )
        },
    )
}

fn faces_cell(t: &Tokens, page: &BrowserPage, item: &BrowserItem) -> Cell {
    if item.editors.is_empty() {
        return Cell::element(String::new(), row());
    }
    let names = item.editors.join(", ");
    let key = format!("{}-faces", item_key(item.id.as_str()));
    let faces = row()
        .key(key.clone())
        .gap(t.layout.space.xxs)
        .center_y()
        .children(item.editors.iter().enumerate().map(|(i, name)| {
            Avatar::new(format!("{key}-{i}"), name.clone())
                .side(t.icons.md)
                .build(t)
        }));
    Cell::element(W::EditingBy.say(page.locale, &[("names", &names)]), faces)
}

fn updated_cell(t: &Tokens, page: &BrowserPage, item: &BrowserItem, size: SizeClass) -> Cell {
    let l = page.locale;
    let when = if item.trashed {
        W::Trashed.text(l).to_owned()
    } else {
        ago_words(l, item.modified.ago_ms)
    };
    let said = W::Updated.say(l, &[("when", &when)]);
    let key = format!("{}-updated", item_key(item.id.as_str()));
    Cell::element(
        said,
        caption(t, size, when).key(key).truncate().a11y_hidden(),
    )
}

pub(super) fn table<S: 'static>(
    t: &Tokens,
    (page, input): (&BrowserPage, &BrowserInput<'_>),
    host: BrowserHost<S>,
    size: SizeClass,
    layer: &mut Vec<El>,
) -> El {
    let l = page.locale;
    let send = host.send;
    let editing = editing_shown(page);
    let rows = page
        .items
        .iter()
        .map(|item| {
            let menu = row_menu(t, page, item, (size, send), layer);
            let more = W::More.say(l, &[("name", &item.name)]);
            let mut cells = vec![
                name_cell(t, page, item, (input, host), size),
                owner_cell(t, page, item, size),
            ];
            if editing {
                cells.push(faces_cell(t, page, item));
            }
            cells.push(updated_cell(t, page, item, size));
            cells.push(Cell::element(more, menu));
            ViewRow::new(item.id.as_str(), item.name.clone())
                .selected(page.is_selected(&item.id))
                .cells(cells)
        })
        .collect();
    let all = page.all_selected();
    TableView::<S>::new(ITEMS_KEY, W::Items.text(l))
        .columns(columns(t, page, size))
        .rows(rows)
        .size_class(size)
        .locale(l)
        .on_select(move |s: &mut S, id: &str| {
            send(s, BrowserIntent::ToggleSelect(RowRef(id.to_owned())));
        })
        .on_select_all(move |s: &mut S| {
            let intent = if all {
                BrowserIntent::ClearSelection
            } else {
                BrowserIntent::SelectAll
            };
            send(s, intent);
        })
        .on_activate(move |s: &mut S, id: &str| send(s, BrowserIntent::Open(RowRef(id.to_owned()))))
        .on_sort(move |s: &mut S, column: &str| {
            let to = if column == COL_NAME {
                BrowserSort::Name
            } else {
                BrowserSort::Updated
            };
            send(s, BrowserIntent::SortBy(to));
        })
        .build(t)
}
