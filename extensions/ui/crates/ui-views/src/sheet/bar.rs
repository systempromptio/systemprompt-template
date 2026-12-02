//! The formula bar: the active cell's reference, the field that shows its
//! input and edits the same draft as the cell (whichever is typed in, the
//! other follows), and the number format menu for the selected range.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::menu::{Menu, MenuItem};
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, TextEdit, row};
use systemprompt_ui_components::typography;

use super::format::NumberFormat;
use super::intent::{SheetHost, SheetIntent};
use super::keys::{BAR_FIELD, field_key};
use super::model::SheetAccess;
use super::selection::cell_ref;
use super::state::SheetState;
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

fn formats<S: SheetHost>(t: &Tokens, s: &SheetState, layer: &mut Vec<El>) -> El {
    let l = s.locale;
    let now = format_word(&current(s)).text(l);
    let trigger = ButtonProps::new("sheet-format", now)
        .kind(ButtonKind::Ghost)
        .tooltip(W::Formats.text(l), Vec::<String>::new())
        .disabled(s.access == SheetAccess::View)
        .view(t, |s: &mut S| {
            let sheet = s.sheet();
            sheet.format_menu = !sheet.format_menu;
        });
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
    menu.build(t, layer)
}

pub(crate) fn formula_bar<S: SheetHost>(t: &Tokens, s: &SheetState, layer: &mut Vec<El>) -> El {
    let l = s.locale;
    let place = typography::mono(t, s.size, cell_ref(s.selection.head))
        .key("sheet-ref")
        .label(W::CellRef.text(l))
        .min_w(s.metrics.head);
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
        .role("toolbar")
        .label(W::FormulaBar.text(l))
        .w_full()
        .gap(t.layout.space.sm)
        .px(t.layout.space.sm)
        .center_y()
        .child(place)
        .child(field.grow(1.0))
        .child(formats::<S>(t, s, layer))
}
