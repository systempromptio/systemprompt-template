//! The document editor's chrome, as the web workspace draws it.
//!
//! The format toolbar (paragraph style, undo and redo, marks, link, lists,
//! inserts, the mode switch at its end, the low priority tools behind More
//! when the row runs short), the body as a page on the canvas, the bubble
//! over a selection,
//! the slash menu, the link editor, the table tools, the mention picker,
//! the Markdown source view, the word count and the saving and access
//! states. The body itself is the editor kit's; the chrome wraps it. A press
//! never edits the document here: it hands the host an [`EditorIntent`].

pub mod collab;

mod bindings;
mod bubble;
mod buttons;
mod canvas;
mod float;
mod keys;
mod markdown;
mod menus;
mod model;
mod source;
mod status;
mod table;
mod toolbar;
mod words;

pub use bindings::editor_bindings;
pub use canvas::doc_mode_bar;
pub use keys::{SlashItem, mention_people, menu_key, slash_items};
pub use markdown::{SourceBlock, SourceKind, SourceRun, markdown_source};
pub use model::{
    BlockStyle, CaretMenu, DocSave, EditAccess, EditorChrome, InlineMark, Insertion, MarkSet,
    ReadReason, TableSpot,
};
pub use source::{LiveSource, LiveSourceError};
pub use status::{JOINING_KEY, SAVE_KEY, SaveStatus, joining_chip, read_reason_words, save_chip};

use systemprompt_ui_components::anchored_popover::{Access, AnchoredPopover, AnchoredState};
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, KeyEvent, TextEdit, col};

use crate::drive::workspace::ModeSend;
use crate::transcript::RowRef;
use words::ChromeWords as W;

pub const EDITOR_KEY: &str = "doc-editor";

/// What a press or a key in the editor's chrome asks the host to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EditorIntent {
    Undo,
    Redo,
    SetStyle(BlockStyle),
    ToggleMark(InlineMark),
    ClearFormat,
    Indent,
    Outdent,
    Insert(Insertion),
    // Why: the host offers the link popover's spot at the selection.
    EditLink,
    SaveLink,
    RemoveLink,
    // Why: the host opens the workspace's comment popup on the selection.
    Comment,
    ToggleStyles,
    ToggleMore,
    MenuUp,
    MenuDown,
    MenuPick,
    MenuClose,
    PickPerson(RowRef),
    AddRow,
    RemoveRow,
    AddColumn,
    RemoveColumn,
    ToggleHeaderRow,
    ToggleSource,
    Retry,
}

/// How a chrome view hands an intent to the host's state.
pub type Send<S> = fn(&mut S, EditorIntent);

/// The host's lenses onto its editor state and its intent handler.
#[derive(Debug)]
pub struct EditorHost<S> {
    pub chrome: fn(&mut S) -> &mut EditorChrome,
    pub link: Access<S>,
    pub send: Send<S>,
    pub mode: ModeSend<S>,
}

impl<S> Clone for EditorHost<S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S> Copy for EditorHost<S> {}

/// What the host holds for the chrome's kit parts this frame.
///
/// The bubble over the selection, the link popover and its address field, the
/// width the editor's own pane is laid out in (not the window's), and the read
/// or edit switch, `(can_edit, editing)`, when the host offers one.
#[derive(Debug, Clone, Copy)]
pub struct EditorParts<'a> {
    pub bubble: &'a AnchoredState,
    pub link: &'a AnchoredState,
    pub address: &'a TextEdit,
    pub size: SizeClass,
    pub width: f32,
    pub mode: Option<(bool, bool)>,
}

// Why: the body is the editor kit's view (or anything the host draws); the
// chrome wraps it so the slash and mention menus take their keys before
// the field does. Overlays mount in `layer`, the host's root overlay.
pub fn editor_chrome<S: 'static>(
    t: &Tokens,
    chrome: &EditorChrome,
    parts: EditorParts<'_>,
    host: EditorHost<S>,
    (body, layer): (El, &mut Vec<El>),
) -> El {
    let size = parts.size;
    let send = host.send;
    let lens = host.chrome;
    let body = chrome.source.as_ref().map_or(body, |markdown| {
        markdown::view::<S>(t, chrome.locale, size, markdown)
    });
    let mut root = col()
        .key(EDITOR_KEY)
        .role("region")
        .label(W::Editor.text(chrome.locale))
        .w_full()
        .h_full()
        .min_h(t.layout.space.none)
        .gap(t.layout.space.xs)
        .on_key(move |state: &mut S, ev: &KeyEvent, _| {
            let Some(intent) = menu_key(lens(state), ev) else {
                return false;
            };
            send(state, intent);
            true
        });
    let offered = parts.mode.map(|flags| (flags, host.mode));
    if chrome.access.editable() && chrome.source.is_none() {
        let bounds = toolbar::Room {
            width: parts.width,
            size,
            mode: offered,
        };
        root = root.child(toolbar::toolbar(t, chrome, &bounds, send, layer));
    } else if let Some((switch, pick)) = offered {
        let why = (!switch.0).then(|| status::read_reason(chrome)).flatten();
        root = root.child(doc_mode_bar(t, (chrome.locale, size), (switch, why), pick));
    }
    if let Some(tools) = table::tools(t, chrome, size, send) {
        root = root.child(tools);
    }
    // Why: the bubble and the caret menus sit over the page, so their stops
    // come after the page's and before the status line under it.
    let bubble = bubble::bubble(t, chrome, parts, send, layer);
    let slash = menus::slash(t, chrome, size, send, layer);
    let mention = menus::mention(t, chrome, size, send, layer);
    link(t, chrome, parts, host, layer);
    root.child(canvas::page(t, size, body))
        .children(bubble)
        .children(slash)
        .children(mention)
        .child(status::status(t, chrome, size, send))
}

fn link<S: 'static>(
    t: &Tokens,
    chrome: &EditorChrome,
    parts: EditorParts<'_>,
    host: EditorHost<S>,
    layer: &mut Vec<El>,
) {
    let send = host.send;
    AnchoredPopover::new("editor-link", host.link)
        .title(W::LinkTitle.text(chrome.locale))
        .locale(chrome.locale)
        .size_class(parts.size)
        .editable(chrome.access.editable())
        .on_send(move |state: &mut S| send(state, EditorIntent::SaveLink))
        .build(t, parts.link, parts.address, layer);
}
