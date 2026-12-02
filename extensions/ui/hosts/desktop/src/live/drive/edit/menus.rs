//! The slash and mention menus opened from the word typed before the caret,
//! a picked person written in as a mention, the typed trigger taken out
//! when a slash item is picked, and a table's header row switched; each
//! written through the live replica so it leaves as an update.

use systemprompt_ui_views::components::editor::{
    BlockKey, EditMark, EditOp, Inline, MarkSpan, SourceChange,
};
use systemprompt_ui_views::components::mention_field::Person;
use systemprompt_ui_views::editor::CaretMenu;
use systemprompt_ui_views::transcript::RowRef;

use super::super::super::LiveApp;
use super::DocEdit;
use super::follow::{local, sent};
use super::intents::middle;

const SLASH: char = '/';
const AT: char = '@';

/// The word typed before the caret: where it sits and what it says.
struct Typed {
    block: BlockKey,
    cell: usize,
    start: usize,
    end: usize,
    word: String,
    whole: bool,
}

fn typed(edit: &DocEdit) -> Option<Typed> {
    let doc = edit.editor.doc();
    let caret = doc.caret();
    let block = doc.blocks().get(caret.block)?;
    let text = &block.cells.get(caret.cell)?.text;
    let before = text.get(..caret.offset)?;
    let start = before.rfind(char::is_whitespace).map_or(0, |at| {
        at + before[at..].chars().next().map_or(1, char::len_utf8)
    });
    Some(Typed {
        block: block.key,
        cell: caret.cell,
        start,
        end: caret.offset,
        word: before[start..].to_owned(),
        whole: start == 0,
    })
}

fn set(
    menu: &mut Option<CaretMenu>,
    query: Option<&str>,
    at: systemprompt_ui_views::components::anchored_popover::Anchor,
) {
    match (query, menu.as_mut()) {
        (None, _) => *menu = None,
        (Some(q), Some(open)) => {
            if open.query != q {
                q.clone_into(&mut open.query);
                open.active = 0;
            }
        },
        (Some(q), None) => {
            *menu = Some(CaretMenu {
                query: q.to_owned(),
                active: 0,
                at,
            });
        },
    }
}

// Why: run in every flush; a menu opens or follows only when the word
// before the caret changed, so a menu closed with Escape stays closed
// until the reader types again.
pub(super) fn follow_menus(app: &mut LiveApp) {
    let at = middle(app);
    let people: Vec<Person> = app
        .drive
        .actions
        .people
        .iter()
        .map(|p| Person {
            id: p.user_id.to_string(),
            name: p.name.clone().unwrap_or_else(|| p.user_id.to_string()),
        })
        .collect();
    let edit = &mut app.drive.ui.edit;
    edit.chrome.people = people;
    let editable = edit.live.as_ref().is_some_and(|l| l.session.editable());
    let now = typed(edit).filter(|_| editable);
    let word = now.as_ref().map(|t| t.word.clone()).unwrap_or_default();
    if word == edit.word {
        return;
    }
    edit.word.clone_from(&word);
    let slash = now
        .as_ref()
        .filter(|t| t.whole)
        .and_then(|t| t.word.strip_prefix(SLASH));
    let mention = now.as_ref().and_then(|t| t.word.strip_prefix(AT));
    set(&mut edit.chrome.slash, slash, at);
    set(&mut edit.chrome.mention, mention, at);
}

fn write(app: &mut LiveApp, ops: Vec<EditOp>, change: &SourceChange) {
    local(app);
    let edit = &mut app.drive.ui.edit;
    let Some(source) = edit.live.as_mut().and_then(|l| l.source.as_mut()) else {
        return;
    };
    if let Err(error) = source.apply(&ops) {
        tracing::warn!(%error, "the menu's edit did not reach the live replica");
        return;
    }
    edit.editor.refresh(&*source, change);
    edit.word.clear();
    sent(app, ops);
}

fn cut(t: &Typed) -> EditOp {
    EditOp::DeleteText {
        block: t.block,
        cell: t.cell,
        range: t.start..t.end,
        removed: Inline {
            text: t.word.clone(),
            marks: Vec::new(),
        },
    }
}

// Why: a picked slash item replaces the typed `/query`; the style or
// insert itself is the editor's command, run after this.
pub(super) fn strip_slash(app: &mut LiveApp) {
    let Some(t) = typed(&app.drive.ui.edit).filter(|t| t.word.starts_with(SLASH)) else {
        return;
    };
    let change = SourceChange::Blocks(vec![t.block]);
    write(app, vec![cut(&t)], &change);
}

// Why: the typed `@query` becomes the person's name, marked as a mention
// of them.
pub(super) fn mention(app: &mut LiveApp, person: &RowRef) {
    let edit = &app.drive.ui.edit;
    let Some(name) = edit
        .chrome
        .people
        .iter()
        .find(|p| p.id == person.0)
        .map(|p| p.name.clone())
    else {
        return;
    };
    let Some(t) = typed(edit).filter(|t| t.word.starts_with(AT)) else {
        return;
    };
    let label = format!("{AT}{name}");
    let insert = EditOp::InsertText {
        block: t.block,
        cell: t.cell,
        at: t.start,
        text: Inline {
            marks: vec![MarkSpan::new(
                0..label.len(),
                EditMark::Mention(person.0.clone()),
            )],
            text: label,
        },
    };
    let change = SourceChange::Blocks(vec![t.block]);
    write(app, vec![cut(&t), insert], &change);
}

// Why: the kit's editor has no command for a table's header row; the
// replica switches it on the table the caret's row sits in.
pub(super) fn header_row(app: &mut LiveApp) {
    local(app);
    let edit = &mut app.drive.ui.edit;
    let doc = edit.editor.doc();
    let Some(key) = doc.blocks().get(doc.caret().block).map(|b| b.key) else {
        return;
    };
    let Some(source) = edit.live.as_mut().and_then(|l| l.source.as_mut()) else {
        return;
    };
    match source.toggle_header_row(key) {
        Ok(true) => edit.editor.refresh(&*source, &SourceChange::Structure),
        Ok(false) => return,
        Err(error) => {
            tracing::warn!(%error, "the header row did not switch");
            return;
        },
    }
    sent(app, Vec::new());
}
