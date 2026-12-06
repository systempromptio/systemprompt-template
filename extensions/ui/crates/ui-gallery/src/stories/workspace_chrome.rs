//! The chrome of a document workspace: the toolbar and the workspace bar.

use systemprompt_ui_components::glyphs;
use systemprompt_ui_components::menu::{Menu, MenuItem};
use systemprompt_ui_components::page_head::WorkspaceBar;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::tabs::segmented::SegmentedProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, row, text};
use systemprompt_ui_components::toolbar::{Tool, ToolGroup, ToolbarProps};

use crate::story::{Gallery, Story, ignore, page_with};

#[derive(Debug, Clone, Copy)]
enum Act {
    Pressed,
}

// Why: the overflowed story's width, in steps of the largest space token.
const NARROW_STEPS: f32 = 4.0;

const fn send(_: &mut Gallery, _: Act) {}

const fn flag(_: &mut Gallery, _: bool) {}

fn toolbar(t: &Tokens, fit: Option<(f32, SizeClass)>, open: bool) -> El {
    let mut layer = Vec::new();
    let style = Menu::new(
        "style",
        "Paragraph style",
        text("Body").key("style-trigger"),
    )
    .item(MenuItem::new("heading", "Heading").on_select(ignore))
    .item(
        MenuItem::new("body", "Body")
            .checked(true)
            .on_select(ignore),
    );
    let mode = SegmentedProps::new(
        "mode",
        "Mode",
        vec!["Edit".to_owned(), "Suggest".to_owned()],
    )
    .selected(Some(0))
    .view(t, |_: &mut Gallery, _| {});
    let mut props = ToolbarProps::new("toolbar", "Formatting")
        .group(
            ToolGroup::new()
                .tool(Tool::icon("undo", &glyphs::REFRESH, "Undo", Act::Pressed))
                .tool(Tool::icon("history", &glyphs::INBOX, "History", Act::Pressed).low()),
        )
        .group(ToolGroup::new().menu(style))
        .group(
            ToolGroup::new()
                .tool(Tool::icon("raise", &glyphs::ARROW_UP, "Raise", Act::Pressed).toggled(true))
                .tool(Tool::icon("branch", &glyphs::GIT_BRANCH, "Branch", Act::Pressed).low())
                .tool(Tool::icon("link", &glyphs::GLOBE, "Link", Act::Pressed).low())
                .tool(
                    Tool::icon("grid", &glyphs::GRID, "Table", Act::Pressed)
                        .low()
                        .disabled(true),
                ),
        )
        .trailing(mode)
        .more_open(open);
    if let Some((width, size)) = fit {
        props = props.fit(width, size);
    }
    let el = props.build(t, &mut layer, send, flag);
    page_with(t, el, layer)
}

fn bar(t: &Tokens, size: SizeClass) -> El {
    let mut layer = Vec::new();
    let el = WorkspaceBar::new("workspace", "Quarterly plan")
        .size_class(size)
        .back(&glyphs::ARROW_LEFT, Act::Pressed)
        .name_menu(
            vec![MenuItem::new("rename", "Rename").on_select(ignore)],
            false,
        )
        .badge("Doc")
        .status(text("Saved").key("saved"))
        .faces(row().key("faces").child(text("2 editing")))
        .action(Tool::icon(
            "history",
            &glyphs::INBOX,
            "History",
            Act::Pressed,
        ))
        .action(Tool::icon(
            "settings",
            &glyphs::GEAR,
            "Settings",
            Act::Pressed,
        ))
        .primary("Share", Act::Pressed)
        .build(t, &mut layer, send, (flag, flag));
    page_with(t, el, layer)
}

pub(super) const STORIES: &[Story] = &[
    story!(
        "toolbar/full",
        "Toolbar",
        "toolbar",
        "Every tool in its group, parted by dividers, the toggled one filled, a style menu and a trailing mode switch.",
        |t, _| toolbar(t, None, false)
    ),
    story!(
        "toolbar/overflowed",
        "Toolbar, overflowed",
        "toolbar",
        "A narrow toolbar: the low priority tools have moved into an open More menu.",
        |t, _| toolbar(
            t,
            Some((t.layout.space.xxxl * NARROW_STEPS, SizeClass::Regular)),
            true
        )
    ),
    story!(
        "workspace_bar/wide",
        "Workspace bar",
        "workspace",
        "One row: back, the name, a format badge, the save state, faces, icon actions and the primary button.",
        |t, _| bar(t, SizeClass::Wide)
    ),
    compact_story!(
        "workspace_bar/compact",
        "Workspace bar, compact",
        "workspace",
        "Still one row: the badge and status drop and the icon actions fold into a More menu.",
        |t, _| bar(t, SizeClass::Compact)
    ),
];
