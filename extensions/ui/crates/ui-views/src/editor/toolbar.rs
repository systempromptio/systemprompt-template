//! The format toolbar on the kit's toolbar: the paragraph style menu, undo
//! and redo, the marks, the link, the lists and indents, the inserts and
//! clear formatting, each group parted by a divider, the mode switch at the
//! far end. When the row runs short the low priority tools go behind More.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::glyphs as g;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::menu::{Menu, MenuItem};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Icon};
use systemprompt_ui_components::toolbar::{Tool, ToolGroup, ToolbarProps};

use super::bindings::shortcut;
use super::model::{BlockStyle, EditorChrome, InlineMark, Insertion};
use super::words::ChromeWords as W;
use super::{EditorIntent, Send};
use crate::drive::touch_target;
use crate::drive::workspace::{ModeSend, doc_mode_switch};

pub(super) const TOOLBAR_KEY: &str = "editor-toolbar";

// Why: the room the mode switch takes at the row's end, in body-text ems:
// two short words in their segments.
const MODE_EMS: f32 = 11.0;

fn tool(
    key: &str,
    icon: &'static Icon,
    word: W,
    locale: Locale,
    intent: EditorIntent,
) -> Tool<EditorIntent> {
    let keys = shortcut(&intent);
    let mut tool = Tool::icon(format!("editor-{key}"), icon, word.text(locale), intent);
    if let Some(keys) = keys {
        tool = tool.shortcut(keys);
    }
    tool
}

const fn mark_icon(mark: InlineMark) -> &'static Icon {
    match mark {
        InlineMark::Bold => &g::BOLD,
        InlineMark::Italic => &g::ITALIC,
        InlineMark::Underline => &g::UNDERLINE,
        InlineMark::Strike => &g::STRIKE,
        InlineMark::Code => &g::CODE,
    }
}

const fn insert_icon(it: Insertion) -> &'static Icon {
    match it {
        Insertion::Divider => &g::DIVIDER,
        Insertion::PageBreak => &g::PAGE_BREAK,
        Insertion::Table => &g::TABLE,
    }
}

fn styles<S: 'static>(t: &Tokens, c: &EditorChrome, size: SizeClass, send: Send<S>) -> Menu {
    let locale = c.locale;
    let trigger = ButtonProps::new("editor-style", c.style.word().text(locale))
        .glyph(&g::TEXT_STYLE)
        .kind(ButtonKind::Ghost)
        .size(ButtonSize::Small)
        .view(t, move |state: &mut S| {
            send(state, EditorIntent::ToggleStyles);
        })
        .min_h(touch_target(t, size));
    let mut menu = Menu::new("editor-style-list", W::Style.text(locale), trigger)
        .open(c.styles_open)
        .row_height(size.is_compact().then(|| touch_target(t, size)))
        .on_close(move |state: &mut S| send(state, EditorIntent::MenuClose));
    for style in BlockStyle::ALL {
        let intent = EditorIntent::SetStyle(style);
        menu = menu.item(
            MenuItem::new(
                format!("editor-style-{}", style.slug()),
                style.word().text(locale),
            )
            .checked(c.style == style)
            .on_select(move |state: &mut S| send(state, intent.clone())),
        );
    }
    menu
}

fn marks(c: &EditorChrome) -> ToolGroup<EditorIntent> {
    InlineMark::ALL
        .into_iter()
        .fold(ToolGroup::new(), |group, mark| {
            let item = tool(
                mark.slug(),
                mark_icon(mark),
                mark.word(),
                c.locale,
                EditorIntent::ToggleMark(mark),
            )
            .toggled(c.marks.has(mark));
            let kept = matches!(mark, InlineMark::Bold | InlineMark::Italic);
            group.tool(if kept { item } else { item.low() })
        })
}

fn lists(c: &EditorChrome) -> ToolGroup<EditorIntent> {
    let l = c.locale;
    ToolGroup::new()
        .tool(
            tool(
                "bullet",
                &g::LIST_BULLETS,
                W::Bulleted,
                l,
                EditorIntent::SetStyle(BlockStyle::Bulleted),
            )
            .toggled(c.style == BlockStyle::Bulleted)
            .low(),
        )
        .tool(
            tool(
                "numbered",
                &g::LIST_NUMBERS,
                W::Numbered,
                l,
                EditorIntent::SetStyle(BlockStyle::Numbered),
            )
            .toggled(c.style == BlockStyle::Numbered)
            .low(),
        )
        .tool(tool("outdent", &g::OUTDENT, W::Outdent, l, EditorIntent::Outdent).low())
        .tool(tool("indent", &g::INDENT, W::Indent, l, EditorIntent::Indent).low())
}

fn inserts(c: &EditorChrome) -> ToolGroup<EditorIntent> {
    let group = Insertion::ALL
        .into_iter()
        .fold(ToolGroup::new(), |group, it| {
            group.tool(
                tool(
                    it.slug(),
                    insert_icon(it),
                    it.word(),
                    c.locale,
                    EditorIntent::Insert(it),
                )
                .low(),
            )
        });
    group.tool(
        tool(
            "clear",
            &g::CLEAR_FORMAT,
            W::ClearFormat,
            c.locale,
            EditorIntent::ClearFormat,
        )
        .low(),
    )
}

/// What the toolbar draws beside the chrome: the width it is laid out in
/// and the mode switch, when the host offers one.
pub(super) struct Room<S> {
    pub width: f32,
    pub size: SizeClass,
    pub mode: Option<((bool, bool), ModeSend<S>)>,
}

systemprompt_ui_components::opaque_debug!(Room<S>; S);

pub(super) fn toolbar<S: 'static>(
    t: &Tokens,
    c: &EditorChrome,
    room: &Room<S>,
    send: Send<S>,
    layer: &mut Vec<El>,
) -> El {
    let (locale, size) = (c.locale, room.size);
    let history = ToolGroup::new()
        .tool(tool("undo", &g::UNDO, W::Undo, locale, EditorIntent::Undo).disabled(!c.can_undo))
        .tool(tool("redo", &g::REDO, W::Redo, locale, EditorIntent::Redo).disabled(!c.can_redo));
    let link = ToolGroup::new().tool(
        tool("link", &g::LINK, W::Link, locale, EditorIntent::EditLink).toggled(c.link.is_some()),
    );
    let s = &t.layout.space;
    let mut taken = s.sm + s.sm;
    let mut props = ToolbarProps::new(TOOLBAR_KEY, W::Toolbar.text(locale))
        .locale(locale)
        .group(ToolGroup::new().menu(styles(t, c, size, send)))
        .group(history)
        .group(marks(c))
        .group(link)
        .group(lists(c))
        .group(inserts(c))
        .more_open(c.more_open);
    if let Some((flags, pick)) = room.mode {
        taken = t.kit.ty.ui.size.mul_add(MODE_EMS, taken);
        props = props.trailing(doc_mode_switch(t, locale, flags, pick));
    }
    props.fit((room.width - taken).max(s.none), size).build(
        t,
        layer,
        move |state: &mut S, intent: EditorIntent| send(state, intent),
        move |state: &mut S, open: bool| {
            let intent = if open {
                EditorIntent::ToggleMore
            } else {
                EditorIntent::MenuClose
            };
            send(state, intent);
        },
    )
}
