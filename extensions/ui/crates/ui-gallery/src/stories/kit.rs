//! The kit parts added for the UX bar: the notched surface and brand mark,
//! the command palette, the toast queue, skeleton rows, the split pane, the
//! leading and trailing drawers and wrapped code.

use systemprompt_ui_components::code::CodeBlock;
use systemprompt_ui_components::drawer::{Drawer, DrawerSide, DrawerState};
use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::list_row::ListRow;
use systemprompt_ui_components::palette::{
    self, CommandPalette, PaletteEntry, PaletteEvents, PaletteState,
};
use systemprompt_ui_components::skeleton::{RowKind, skeleton_list};
use systemprompt_ui_components::split::{PaneState, SplitPane};
use systemprompt_ui_components::surface::{Elevation, Notch, Surface, brand_mark};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row, text};
use systemprompt_ui_components::theme::rune_kit::root;
use systemprompt_ui_components::toast::{ToastQueue, ToastSpec};

use crate::story::{Gallery, Story, ignore, page, page_with};

const LONG_SOURCE: &str = "fn main() {\n    let greeting = \"a line long enough that a narrow block wraps it rather than scrolling sideways\";\n    println!(\"{greeting}\");\n}";

pub(crate) fn palette_open() -> PaletteState {
    let mut state = PaletteState::default();
    palette::open(&mut state);
    state
}

pub(crate) fn toasts_seeded() -> ToastQueue {
    let mut q = ToastQueue::default();
    q.push(
        ToastSpec::new(Tone::Success, "Session archived")
            .description("It moved to the archive.")
            .undo("Undo"),
        0.0,
    );
    q.push(ToastSpec::new(Tone::Info, "Model switched"), 0.0);
    q
}

// Why: the gallery's sidebar at the shell's default width.
pub(crate) fn pane() -> PaneState {
    PaneState::new(240.0)
}

fn entries() -> Vec<PaletteEntry> {
    vec![
        PaletteEntry::new("session.new", "New session", "Sessions").keybind("Ctrl+N"),
        PaletteEntry::new("session.find", "Find a session", "Sessions").keybind("Ctrl+P"),
        PaletteEntry::new("model.switch", "Switch model", "Models"),
        PaletteEntry::new("settings.open", "Open settings", "App").keybind("Ctrl+,"),
    ]
}

fn body(t: &Tokens, copy: &str, key: &str) -> El {
    text(copy.to_owned())
        .key(key.to_owned())
        .font(t.kit.ty.ui)
        .color(t.kit.c.text_base)
}

// Why: a sample surface is three tall rows high, room for its words.
const CARD_ROWS: f32 = 3.0;

fn surfaces(t: &Tokens) -> El {
    let s = &t.layout.space;
    let card = |key: &str, label: &str, note: &str, elevation, notch| {
        Surface::new(key)
            .label(label)
            .elevation(elevation)
            .notch(notch)
            .child(
                text(label.to_owned())
                    .font(t.headings.title)
                    .color(t.kit.c.text_base),
            )
            .child(
                text(note.to_owned())
                    .key(format!("{key}-copy"))
                    .font(t.kit.ty.text_small)
                    .color(t.kit.c.text_muted)
                    .wrap()
                    .w_full(),
            )
            .build(t)
            .grow(1.0)
            .min_h(t.layout.row_tall * CARD_ROWS)
    };
    page(
        t,
        col()
            .gap(s.xl)
            .child(
                row()
                    .gap(s.xl)
                    .child(card(
                        "raised",
                        "Raised",
                        "A card on the page: a hairline edge and a close shadow.",
                        Elevation::Raised,
                        Notch::Medium,
                    ))
                    .child(card(
                        "floating",
                        "Floating",
                        "A popover or the composer: a soft shadow lifts it.",
                        Elevation::Floating,
                        Notch::Medium,
                    ))
                    .child(card(
                        "overlay",
                        "Overlay",
                        "A dialog or the palette: the deepest shadow.",
                        Elevation::Overlay,
                        Notch::Large,
                    )),
            )
            .child(brand_mark(t, "mark", t.icons.lg * 2.0)),
    )
}

fn palette_view(t: &Tokens, g: &Gallery) -> El {
    let mut layer = Vec::new();
    let list = entries();
    let el = CommandPalette::new("palette", "Commands", &list)
        .trigger_label("Commands  Ctrl+K")
        .build(
            t,
            &g.palette,
            PaletteEvents {
                access: |g: &mut Gallery| &mut g.palette,
                intent: Box::new(|_: &mut Gallery, _: &str| {}),
                on_close: |_| {},
            },
            &mut layer,
        );
    page_with(t, el, layer)
}

fn toasts(t: &Tokens, g: &Gallery) -> El {
    let region = g.toasts.view(
        t,
        "Notifications",
        |g: &mut Gallery| &mut g.toasts,
        |_: &mut Gallery, _| {},
    );
    root(page(t, col()), [region])
}

fn skeleton(t: &Tokens, kind: RowKind) -> El {
    page(t, skeleton_list(t, "sessions", "Loading sessions", kind, 4))
}

fn split(t: &Tokens, g: &Gallery) -> El {
    SplitPane::new("split", body(t, "Transcript", "main"))
        .sidebar(
            &g.pane,
            |g: &mut Gallery| &mut g.pane,
            body(t, "Sessions", "side"),
        )
        .build(t)
}

fn drawer(t: &Tokens, side: DrawerSide) -> El {
    let mut open = DrawerState::default();
    open.open();
    let (key, label, rows) = match side {
        DrawerSide::Leading => (
            "sidebar",
            "Sessions",
            ["Refactor the parser", "Release notes", "Flaky test"],
        ),
        DrawerSide::Trailing => ("inspector", "Details", ["Model", "Tokens", "Started"]),
    };
    let mut panel = Drawer::<Gallery>::new(key, label).side(side).child(
        text(label.to_owned())
            .font(t.headings.title)
            .color(t.kit.c.text_base),
    );
    for (i, title) in rows.into_iter().enumerate() {
        panel = panel.child(ListRow::new(format!("{key}-row-{i}"), title).build(t));
    }
    let mut layer = Vec::new();
    panel.build(t, &open, &mut layer);
    page_with(t, body(t, "Transcript", "main"), layer)
}

pub(crate) const STORIES: &[Story] = &[
    story!(
        "surface/elevations",
        "Surface",
        "floating",
        "Notched surfaces on the raised, floating and overlay elevations, and the brand mark.",
        |t, _| surfaces(t)
    ),
    story!(
        "palette/open",
        "Command palette",
        "palette-trigger",
        "The palette open on its search field with every intent, its group and its binding.",
        palette_view
    ),
    story!(
        "toast-queue/undo",
        "Toast queue",
        "toast-0",
        "Two queued toasts in a polite live region, the first with an undo action.",
        toasts
    ),
    story!(
        "skeleton-rows/list",
        "Skeleton rows",
        "sessions",
        "Placeholder rows in a list row's exact geometry, busy for readers.",
        |t, _| skeleton(t, RowKind::Title)
    ),
    story!(
        "skeleton-rows/subtitled",
        "Skeleton rows, subtitled",
        "sessions",
        "Placeholder rows with a title and a subtitle line.",
        |t, _| skeleton(t, RowKind::Subtitled)
    ),
    story!(
        "split-pane/sidebar",
        "Split pane",
        "split",
        "A main pane with an open sidebar beside it.",
        split
    ),
    story!(
        "drawer/leading",
        "Drawer, leading",
        "sidebar-drawer",
        "The sidebar as an open drawer from the leading edge over a scrim; focus is trapped in it.",
        |t, _| drawer(t, DrawerSide::Leading)
    ),
    story!(
        "drawer/trailing",
        "Drawer, trailing",
        "inspector-drawer",
        "The inspector as an open drawer from the trailing edge over a scrim.",
        |t, _| drawer(t, DrawerSide::Trailing)
    ),
    story!(
        "code/wrapped",
        "Code, wrapped",
        "wrapped",
        "A code block with wrapping on: long lines wrap instead of scrolling sideways.",
        |t, _| page(
            t,
            col().w(t.layout.space.xxxl * 6.0).child(
                CodeBlock::new("wrapped", LONG_SOURCE)
                    .language("rust")
                    .wrap(true)
                    .view(t, ignore)
            )
        )
    ),
];
