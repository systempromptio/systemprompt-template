//! The sheet's two bars under the document's: the tool row (copy, and the
//! number format, rows and columns text menus, overflowing into More) and the
//! formula line, the active cell's reference beside the field that shows its
//! input and edits the same draft as the cell.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::glyphs::COMMENT;
use systemprompt_ui_components::layout::edge;
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::menu::{Menu, MenuItem};
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, TextEdit, el, row};
use systemprompt_ui_components::theme::rune_kit::glyphs::COPY;
use systemprompt_ui_components::toolbar::{Tool, ToolGroup, ToolbarProps};
use systemprompt_ui_components::typography;

use super::format::NumberFormat;
use super::intent::{SheetHost, SheetIntent};
use super::keys::{BAR_FIELD, field_key};
use super::look::inks;
use super::model::SheetAccess;
use super::selection::cell_ref;
use super::state::{BarMenu, SheetState};
use super::words::SheetWords as W;

pub(crate) const fn format_word(format: &NumberFormat) -> W {
    match format {
        NumberFormat::General => W::FormatGeneral,
        NumberFormat::Number => W::FormatNumber,
        NumberFormat::Currency => W::FormatCurrency,
        NumberFormat::Percent => W::FormatPercent,
        NumberFormat::Date => W::FormatDate,
        NumberFormat::Scientific => W::FormatScientific,
        NumberFormat::Custom(_) => W::FormatCustom,
    }
}

fn bar_edit<S: SheetHost>(s: &mut S) -> &mut TextEdit {
    &mut s.sheet().bar_field
}

fn current(s: &SheetState) -> NumberFormat {
    let head = s.selection.head;
    s.page()
        .and_then(|p| p.cells.get(&(head.row, head.col)))
        .and_then(|c| c.fmt.as_deref())
        .map_or(NumberFormat::General, NumberFormat::from_code)
}

fn menu_trigger<S: SheetHost>(t: &Tokens, s: &SheetState, key: &str, word: W, menu: BarMenu) -> El {
    let l = s.locale;
    ButtonProps::new(key, word.text(l))
        .kind(ButtonKind::Ghost)
        .tooltip(word.text(l), Vec::<String>::new())
        .disabled(s.access == SheetAccess::View)
        .view(t, move |s: &mut S| s.sheet().toggle_menu(menu))
}

fn formats<S: SheetHost>(t: &Tokens, s: &SheetState) -> Menu {
    let l = s.locale;
    let now = format_word(&current(s)).text(l);
    let trigger = ButtonProps::new("sheet-format", now)
        .kind(ButtonKind::Ghost)
        .tooltip(W::Formats.text(l), Vec::<String>::new())
        .disabled(s.access == SheetAccess::View)
        .view(t, |s: &mut S| s.sheet().toggle_menu(BarMenu::Format));
    let mut menu = Menu::new("sheet-format-menu", W::Formats.text(l), trigger)
        .open(s.format_menu)
        .on_close(|s: &mut S| s.sheet().format_menu = false);
    for format in NumberFormat::NAMED {
        let word = format_word(&format);
        let key = format!("sheet-format-{}", format.code());
        menu = menu.item(
            MenuItem::new(key, word.text(l))
                .on_select(move |s: &mut S| s.sheet_intent(SheetIntent::Format(format.clone()))),
        );
    }
    menu
}

fn lines<S: SheetHost>(t: &Tokens, s: &SheetState, menu: BarMenu) -> Menu {
    use SheetIntent as I;
    let l = s.locale;
    let (key, word, open, items) = match menu {
        BarMenu::Columns => (
            "sheet-columns",
            W::Columns,
            s.columns_menu,
            [
                ("sheet-column-left", W::CmdColumnLeft, I::InsertColumnLeft),
                (
                    "sheet-column-right",
                    W::CmdColumnRight,
                    I::InsertColumnRight,
                ),
                ("sheet-column-delete", W::CmdDeleteColumn, I::DeleteColumn),
            ],
        ),
        _ => (
            "sheet-rows",
            W::Rows,
            s.rows_menu,
            [
                ("sheet-row-above", W::CmdRowAbove, I::InsertRowAbove),
                ("sheet-row-below", W::CmdRowBelow, I::InsertRowBelow),
                ("sheet-row-delete", W::CmdDeleteRow, I::DeleteRow),
            ],
        ),
    };
    let trigger = menu_trigger::<S>(t, s, key, word, menu);
    let mut built = Menu::new(format!("{key}-menu"), word.text(l), trigger)
        .open(open)
        .on_close(move |s: &mut S| s.sheet().close_menus());
    for (item_key, item_word, intent) in items {
        built = built.item(MenuItem::new(item_key, item_word.text(l)).on_select(
            move |s: &mut S| {
                s.sheet().close_menus();
                s.sheet_intent(intent.clone());
            },
        ));
    }
    built
}

pub(crate) fn tool_row<S: SheetHost>(t: &Tokens, s: &SheetState, layer: &mut Vec<El>) -> El {
    let l = s.locale;
    let clipboard = ToolGroup::new()
        .tool(Tool::icon("sheet-copy", &COPY, W::CmdCopy.text(l), SheetIntent::Copy).low());
    let comment = ToolGroup::new().tool(Tool::icon(
        "sheet-comment",
        &COMMENT,
        W::CmdCommentCells.text(l),
        SheetIntent::CommentCells,
    ));
    let width = if s.viewport[0] > 0.0 {
        s.viewport[0] + s.metrics.head
    } else {
        f32::MAX
    };
    ToolbarProps::new("sheet-toolbar", W::Toolbar.text(l))
        .locale(l)
        .fit(width, s.size)
        .more_open(s.more_open)
        .group(clipboard)
        .group(ToolGroup::new().menu(formats::<S>(t, s)))
        .group(ToolGroup::new().menu(lines::<S>(t, s, BarMenu::Rows)))
        .group(ToolGroup::new().menu(lines::<S>(t, s, BarMenu::Columns)))
        .group(comment)
        .build(
            t,
            layer,
            |s: &mut S, intent: SheetIntent| {
                s.sheet().close_menus();
                s.sheet_intent(intent);
            },
            |s: &mut S, open: bool| {
                let sheet = s.sheet();
                if open != sheet.more_open {
                    sheet.toggle_menu(BarMenu::More);
                }
            },
        )
}

pub(crate) fn formula_bar<S: SheetHost>(t: &Tokens, s: &SheetState) -> El {
    let l = s.locale;
    let space = &t.layout.space;
    let place = typography::mono(t, s.size, cell_ref(s.selection.head))
        .key("sheet-ref")
        .label(W::CellRef.text(l))
        .min_w(s.metrics.head);
    let divider = el()
        .key("sheet-ref-divider")
        .w(edge(t))
        .h(t.icons.md)
        .fill(inks(t).rule)
        .a11y_hidden();
    let field = TextFieldProps::new("sheet-bar", W::FormulaBar.text(l))
        .labelless()
        .input_key(BAR_FIELD)
        .view_with(t, &s.bar_field, bar_edit::<S>, |input| {
            input
                .read_only(s.access == SheetAccess::View)
                .on_change(|s: &mut S, _| s.sheet().mirror_from_bar())
                .on_key(field_key::<S>)
        });
    row()
        .key("sheet-bar-row")
        .label(W::FormulaBar.text(l))
        .w_full()
        .gap(space.sm)
        .px(space.sm)
        .py(space.xs)
        .center_y()
        .child(place)
        .child(divider)
        .child(field.grow(1.0))
}
