//! The format toolbar: the paragraph style list, undo and redo, the marks,
//! the link, the lists and indents, the inserts and clear formatting. At
//! Compact only the style, undo, redo, bold, italic and link stay out; the
//! rest sit behind More.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::menu::{Menu, MenuItem};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, row};

use super::model::{BlockStyle, EditorChrome, InlineMark, Insertion};
use super::words::ChromeWords as W;
use super::{EditorIntent, Send};
use crate::drive::touch_target;
use crate::look;

pub(super) const TOOLBAR_KEY: &str = "editor-toolbar";

pub(super) fn tool<S: 'static>(
    t: &Tokens,
    (key, label, kind): (&str, &str, ButtonKind),
    (disabled, size): (bool, SizeClass),
    (send, intent): (Send<S>, EditorIntent),
) -> El {
    ButtonProps::new(key.to_owned(), label.to_owned())
        .kind(kind)
        .size(ButtonSize::Small)
        .disabled(disabled)
        .view(t, move |state: &mut S| send(state, intent.clone()))
        .min_h(look::control_height(t, size).max(touch_target(t, size)))
}

pub(super) const fn toggled(on: bool) -> ButtonKind {
    if on {
        ButtonKind::Secondary
    } else {
        ButtonKind::Ghost
    }
}

// Why: one entry of the toolbar, so the same list draws as buttons or as
// the More menu's items.
struct ToolEntry {
    key: String,
    word: W,
    on: Option<bool>,
    off: bool,
    intent: EditorIntent,
}

fn entry(key: &str, word: W, intent: EditorIntent) -> ToolEntry {
    ToolEntry {
        key: format!("editor-{key}"),
        word,
        on: None,
        off: false,
        intent,
    }
}

fn entries(c: &EditorChrome) -> Vec<ToolEntry> {
    let mut list = vec![
        ToolEntry {
            off: !c.can_undo,
            ..entry("undo", W::Undo, EditorIntent::Undo)
        },
        ToolEntry {
            off: !c.can_redo,
            ..entry("redo", W::Redo, EditorIntent::Redo)
        },
    ];
    list.extend(InlineMark::ALL.into_iter().map(|mark| ToolEntry {
        on: Some(c.marks.has(mark)),
        ..entry(mark.slug(), mark.word(), EditorIntent::ToggleMark(mark))
    }));
    list.push(ToolEntry {
        on: Some(c.link.is_some()),
        ..entry("link", W::Link, EditorIntent::EditLink)
    });
    list.push(entry(
        "bullet",
        W::Bulleted,
        EditorIntent::SetStyle(BlockStyle::Bulleted),
    ));
    list.push(entry(
        "numbered",
        W::Numbered,
        EditorIntent::SetStyle(BlockStyle::Numbered),
    ));
    list.push(entry("outdent", W::Outdent, EditorIntent::Outdent));
    list.push(entry("indent", W::Indent, EditorIntent::Indent));
    list.extend(
        Insertion::ALL
            .into_iter()
            .map(|it| entry(it.slug(), it.word(), EditorIntent::Insert(it))),
    );
    list.push(entry("clear", W::ClearFormat, EditorIntent::ClearFormat));
    list
}

// Why: what stays on the bar at Compact, the web phone bar's few.
const fn kept(e: &ToolEntry) -> bool {
    matches!(
        e.intent,
        EditorIntent::Undo
            | EditorIntent::Redo
            | EditorIntent::EditLink
            | EditorIntent::ToggleMark(InlineMark::Bold | InlineMark::Italic)
    )
}

fn button<S: 'static>(
    t: &Tokens,
    e: ToolEntry,
    (locale, size): (Locale, SizeClass),
    send: Send<S>,
) -> El {
    let kind = e.on.map_or(ButtonKind::Ghost, toggled);
    tool(
        t,
        (&e.key, e.word.text(locale), kind),
        (e.off, size),
        (send, e.intent),
    )
}

fn item<S: 'static>(e: ToolEntry, locale: Locale, send: Send<S>) -> MenuItem {
    let intent = e.intent;
    let mut item = MenuItem::new(e.key, e.word.text(locale))
        .disabled(e.off)
        .on_select(move |state: &mut S| send(state, intent.clone()));
    if let Some(on) = e.on {
        item = item.checked(on);
    }
    item
}

fn styles<S: 'static>(
    t: &Tokens,
    c: &EditorChrome,
    (size, send): (SizeClass, Send<S>),
    layer: &mut Vec<El>,
) -> El {
    let locale = c.locale;
    let trigger = tool(
        t,
        (
            "editor-style",
            c.style.word().text(locale),
            ButtonKind::Secondary,
        ),
        (false, size),
        (send, EditorIntent::ToggleStyles),
    );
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
    menu.build(t, layer)
}

pub(super) fn toolbar<S: 'static>(
    t: &Tokens,
    c: &EditorChrome,
    size: SizeClass,
    send: Send<S>,
    layer: &mut Vec<El>,
) -> El {
    let locale = c.locale;
    let mut bar = row()
        .key(TOOLBAR_KEY)
        .role("toolbar")
        .label(W::Toolbar.text(locale))
        .w_full()
        .gap(t.layout.space.xs)
        .px(t.layout.space.md)
        .center_y()
        .child(styles(t, c, (size, send), layer));
    let (shown, rest): (Vec<ToolEntry>, Vec<ToolEntry>) = entries(c)
        .into_iter()
        .partition(|e| !size.is_compact() || kept(e));
    for e in shown {
        bar = bar.child(button(t, e, (locale, size), send));
    }
    if rest.is_empty() {
        return bar;
    }
    let trigger = tool(
        t,
        ("editor-more", W::More.text(locale), toggled(c.more_open)),
        (false, size),
        (send, EditorIntent::ToggleMore),
    );
    let mut more = Menu::new("editor-more-list", W::More.text(locale), trigger)
        .open(c.more_open)
        .row_height(Some(touch_target(t, size)))
        .on_close(move |state: &mut S| send(state, EditorIntent::MenuClose));
    for e in rest {
        more = more.item(item(e, locale, send));
    }
    bar.child(more.build(t, layer))
}
