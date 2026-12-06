//! The `DynWork` port's pane pieces: the anchored comment popover, the sheet
//! dialog, the drag list, the card grid and the tabbed drawer, each in its
//! states.

use systemprompt_ui_components::anchored_popover::{
    Access, Anchor, AnchoredPopover, AnchoredState,
};
use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::card_grid::{CardGrid, GridCard};
use systemprompt_ui_components::drag_list::{Axis, DragItem, DragList, DragState};
use systemprompt_ui_components::drawer_tabs::{DrawerTab, DrawerTabs, DrawerTabsState};
use systemprompt_ui_components::sheet_dialog::{Guard, SheetAction, SheetDialog};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, TextEdit, text};

use crate::story::{Gallery, SIZE, Story, ignore, page_with};

const BODY: &str = "Quarterly plan, second draft.";

fn comment(
    t: &Tokens,
    note: &str,
    edit: impl Fn(AnchoredPopover<Gallery>) -> AnchoredPopover<Gallery>,
) -> El {
    let mut state = AnchoredState::default();
    state.offer(Anchor {
        x: 120.0,
        y: 96.0,
        w: 160.0,
        h: 20.0,
    });
    let access = Access {
        state: |g: &mut Gallery| &mut g.port.popover,
        edit: |g: &mut Gallery| &mut g.port.note,
    };
    let mut layer = Vec::new();
    edit(AnchoredPopover::new("comment", access)).build(
        t,
        &state,
        &TextEdit::new(note),
        &mut layer,
    );
    page_with(t, text(BODY), layer)
}

fn sheet(t: &Tokens, edit: impl Fn(SheetDialog<Gallery>) -> SheetDialog<Gallery>) -> El {
    let dialog = SheetDialog::new("rename", "Rename document")
        .description("The new name shows everywhere the document is linked.")
        .open(true)
        .child(text(BODY))
        .action(SheetAction::new("rename-cancel", "Cancel", ignore))
        .action(SheetAction::new("rename-save", "Save", ignore).kind(ButtonKind::Primary))
        .on_leave(|_, _| {});
    let mut layer = Vec::new();
    edit(dialog).build(t, &mut layer);
    page_with(t, text(BODY), layer)
}

const STEPS: [&str; 4] = ["Draft", "Review", "Approve", "Publish"];

fn steps(
    t: &Tokens,
    count: usize,
    state: DragState,
    edit: impl Fn(DragList<Gallery>) -> DragList<Gallery>,
) -> El {
    let mut list = DragList::new(
        "steps",
        "Steps",
        |g: &mut Gallery| &mut g.port.drag,
        |_, _, _| {},
    );
    for (i, label) in STEPS.iter().take(count).enumerate() {
        list = list.item(DragItem {
            id: format!("step-{i}"),
            label: (*label).to_owned(),
            body: text(*label),
        });
    }
    let mut layer = Vec::new();
    let el = edit(list).build(t, &state, &mut layer);
    page_with(t, el, layer)
}

fn held() -> DragState {
    let mut state = DragState::default();
    state.hold(0);
    state.hover(2);
    state
}

fn menu() -> DragState {
    let mut state = DragState::default();
    state.open_menu(1);
    state
}

fn cards(t: &Tokens, count: usize, busy: bool, state: DragState) -> El {
    let mut grid = CardGrid::new("cards", "Documents", 640.0, 180.0)
        .busy(busy)
        .reorder(|g: &mut Gallery| &mut g.port.drag, |_, _, _| {});
    for (i, label) in STEPS.iter().take(count).enumerate() {
        grid = grid.card(GridCard {
            id: format!("card-{i}"),
            label: (*label).to_owned(),
            body: text(*label),
        });
    }
    page_with(t, grid.build(t, &state), Vec::new())
}

fn drawer(t: &Tokens, class: SizeClass, state: DrawerTabsState) -> El {
    let body = text(format!("{:?}", state.tab())).key("drawer-content");
    let mut layer = Vec::new();
    let el = DrawerTabs::new("drawer", SIZE.0)
        .tabs(DrawerTab::ALL.to_vec())
        .size_class(class)
        .opener("doc")
        .panes(text(BODY).key("doc"), body)
        .build::<Gallery>(t, &state, &mut layer);
    page_with(t, el, layer)
}

fn opened(tab: DrawerTab, open: bool) -> DrawerTabsState {
    let mut state = DrawerTabsState::new(320.0, 320.0, 720.0);
    state.select(tab);
    state.set_open(open);
    state
}

pub(super) const STORIES: &[Story] = &[
    story!(
        "anchored-popover/empty",
        "Anchored popover",
        "comment-content",
        "A new comment under its anchor, the note focused and Send off.",
        |t, _| comment(t, "", |p| p)
    ),
    story!(
        "anchored-popover/written",
        "Anchored popover, written",
        "comment-content",
        "A written note turns Send on.",
        |t, _| comment(t, "Check the totals", |p| p)
    ),
    story!(
        "anchored-popover/invalid",
        "Anchored popover, invalid",
        "comment-content",
        "A refused note says why.",
        |t, _| comment(t, "Check the totals", |p| p
            .error(Some("The comment was not saved".to_owned())))
    ),
    story!(
        "anchored-popover/read-only",
        "Anchored popover, read-only",
        "comment-content",
        "A read-only document shows the note in place of the field and Send.",
        |t, _| comment(t, "", |p| p.editable(false))
    ),
    story!(
        "sheet-dialog/centred",
        "Sheet dialog",
        "rename-dialog",
        "At Regular a centred card with its actions at the foot.",
        |t, _| sheet(t, |d| d)
    ),
    story!(
        "sheet-dialog/asking",
        "Sheet dialog, asking",
        "rename-dialog",
        "A dirty dialog asks before it closes; Keep editing has focus.",
        |t, _| sheet(t, |d| d
            .guard(Guard {
                dirty: true,
                inner_open: false
            })
            .asking(true))
    ),
    compact_story!(
        "sheet-dialog/compact",
        "Sheet dialog, compact",
        "rename-dialog",
        "At Compact a full sheet with its buttons pinned at the foot.",
        |t, _| sheet(t, |d| d.size_class(SizeClass::Compact))
    ),
    story!(
        "drag-list/rows",
        "Drag list",
        "steps",
        "Items in a column, each with its move menu.",
        |t, _| steps(t, 4, DragState::default(), |l| l)
    ),
    story!(
        "drag-list/held",
        "Drag list, held",
        "steps",
        "An item held: a line shows where it will land.",
        |t, _| steps(t, 4, held(), |l| l)
    ),
    story!(
        "drag-list/menu",
        "Drag list, menu",
        "steps",
        "The move menu open, moves past an end turned off.",
        |t, _| steps(t, 4, menu(), |l| l)
    ),
    story!(
        "drag-list/filmstrip",
        "Drag list, filmstrip",
        "steps",
        "The items in a row.",
        |t, _| steps(t, 4, DragState::default(), |l| l.axis(Axis::Horizontal))
    ),
    story!(
        "drag-list/empty",
        "Drag list, empty",
        "steps",
        "No items: a line says so.",
        |t, _| steps(t, 0, DragState::default(), |l| l)
    ),
    story!(
        "drag-list/disabled",
        "Drag list, disabled",
        "steps",
        "A disabled list cannot be reordered.",
        |t, _| steps(t, 4, DragState::default(), |l| l.disabled(true))
    ),
    story!(
        "card-grid/cards",
        "Card grid",
        "cards",
        "Cards in as many columns as the width holds.",
        |t, _| cards(t, 4, false, DragState::default())
    ),
    story!(
        "card-grid/held",
        "Card grid, held",
        "cards",
        "A card held: a line shows where it will land.",
        |t, _| cards(t, 4, false, held())
    ),
    story!(
        "card-grid/empty",
        "Card grid, empty",
        "cards",
        "No cards: a line says so.",
        |t, _| cards(t, 0, false, DragState::default())
    ),
    story!(
        "card-grid/busy",
        "Card grid, busy",
        "cards",
        "While the cards load the grid says so.",
        |t, _| cards(t, 0, true, DragState::default())
    ),
    story!(
        "drawer-tabs/info",
        "Drawer tabs",
        "drawer",
        "Beside the document, the drawer's tabs over the Info body.",
        |t, _| drawer(t, SizeClass::Regular, opened(DrawerTab::Info, true))
    ),
    story!(
        "drawer-tabs/comments",
        "Drawer tabs, comments",
        "drawer",
        "The Comments tab chosen.",
        |t, _| drawer(t, SizeClass::Regular, opened(DrawerTab::Comments, true))
    ),
    story!(
        "drawer-tabs/closed",
        "Drawer tabs, closed",
        "drawer",
        "Closed, the document takes the width.",
        |t, _| drawer(t, SizeClass::Regular, opened(DrawerTab::Info, false))
    ),
    compact_story!(
        "drawer-tabs/compact",
        "Drawer tabs, compact",
        "drawer-drawer",
        "At Compact the drawer is a full page over the document.",
        |t, _| drawer(t, SizeClass::Compact, opened(DrawerTab::Versions, true))
    ),
];
