//! The sheet tabs under the grid: one per sheet in the kit's drag list, so a
//! drag or Alt with an arrow reorders them, a double press renames one in a
//! kit field, and a button adds a sheet. Read only, they only switch.

use systemprompt_ui_components::drag_list::{Axis, DragItem, DragList, DragState};
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::layout::edge;
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::surface::{Elevation, fill};
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Key, KeyEvent, TextEdit, Tx, row};
use systemprompt_ui_components::theme::rune_kit::glyphs;
use systemprompt_ui_components::typography;

use super::intent::{SheetHost, SheetIntent, SheetReport};
use super::model::SheetAccess;
use super::state::SheetState;
use super::words::SheetWords as W;

fn drag<S: SheetHost>(s: &mut S) -> &mut DragState {
    &mut s.sheet().tab_drag
}

fn moved<S: SheetHost>(s: &mut S, from: usize, to: usize) {
    s.sheet_report(SheetReport::Moved { from, to });
}

fn rename_edit<S: SheetHost>(s: &mut S) -> &mut TextEdit {
    &mut s.sheet().rename_field
}

fn rename_key<S: SheetHost>(s: &mut S, ev: &KeyEvent, _: &mut Tx) -> bool {
    match ev.key {
        Key::Enter => s.sheet_intent(SheetIntent::EndRename { keep: true }),
        Key::Escape => s.sheet_intent(SheetIntent::EndRename { keep: false }),
        _ => return false,
    }
    true
}

fn tab<S: SheetHost>(t: &Tokens, s: &SheetState, i: usize) -> El {
    let name = s.sheet_name(i);
    let renaming = s
        .pages
        .get(i)
        .is_some_and(|p| s.renaming.as_ref() == Some(&p.id));
    if renaming {
        return TextFieldProps::new(format!("sheet-rename-{i}"), W::RenameField.text(s.locale))
            .labelless()
            .autofocus()
            .view_with(t, &s.rename_field, rename_edit::<S>, |input| {
                input
                    .on_key(rename_key::<S>)
                    .on_blur(|s: &mut S, _| s.sheet_intent(SheetIntent::EndRename { keep: true }))
            });
    }
    let words = if i == s.active {
        typography::body_strong(t, s.size, name.clone())
    } else {
        typography::body(t, s.size, name.clone())
    };
    let tab = row()
        .key(format!("sheet-tab-{i}"))
        .role("tab")
        .label(name)
        .focus_selected(i == s.active)
        .px(t.layout.space.sm)
        .py(t.layout.space.xxs)
        .center_y()
        .radius(t.layout.control_radius)
        .child(words.truncate());
    let tab = if i == s.active {
        tab.fill(t.colors.interaction_selected)
    } else {
        tab
    };
    tab.on_press(move |s: &mut S| s.sheet().select_sheet(i))
        .on_double_press(move |s: &mut S| s.sheet().start_rename(i))
}

pub(crate) fn sheet_tabs<S: SheetHost>(t: &Tokens, s: &SheetState, layer: &mut Vec<El>) -> El {
    let l = s.locale;
    let view = s.access == SheetAccess::View;
    let mut list = DragList::new("sheet-tabs", W::Tabs.text(l), drag::<S>, moved::<S>)
        .axis(Axis::Horizontal)
        .locale(l)
        .size_class(s.size)
        .disabled(view);
    for (i, page) in s.pages.iter().enumerate() {
        list = list.item(DragItem {
            id: page.id.as_str().to_owned(),
            label: s.sheet_name(i),
            body: tab::<S>(t, s, i),
        });
    }
    let strip = list.build(t, &s.tab_drag, layer);
    let mut bar = row()
        .key("sheet-tab-strip")
        .role("tablist")
        .label(W::Tabs.text(l))
        .w_full()
        .min_h(s.size.bar_height(t))
        .gap(t.layout.space.xs)
        .px(t.layout.space.sm)
        .center_y()
        .fill(fill(t, Elevation::Flat))
        .border_sides(
            [
                edge(t),
                t.layout.space.none,
                t.layout.space.none,
                t.layout.space.none,
            ],
            t.kit.c.border_base,
        )
        .child(strip);
    if !view {
        let add = IconButtonProps::new("sheet-add", &glyphs::PLUS, W::AddSheet.text(l))
            .kind(IconButtonKind::Ghost)
            .view(t, |s: &mut S| s.sheet_intent(SheetIntent::AddSheet));
        bar = bar.child(add);
    }
    bar
}
