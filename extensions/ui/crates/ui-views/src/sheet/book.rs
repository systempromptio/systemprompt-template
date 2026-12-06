//! The sheet tabs answering intents: add, rename, reorder, delete and step
//! between sheets. Adding waits for the document to name the new sheet;
//! the rest is applied here at once.

use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::theme::rune::TextEdit;

use super::intent::{SheetIntent, SheetReport};
use super::model::SheetEdit;
use super::selection::GridSelection;
use super::state::SheetState;
use super::words::SheetWords as W;

impl SheetState {
    pub(crate) fn apply_tabs(&mut self, intent: &SheetIntent) {
        let len = self.pages.len();
        match intent {
            SheetIntent::AddSheet => self.add_sheet(),
            SheetIntent::RenameSheet => self.start_rename(self.active),
            SheetIntent::DeleteSheet => self.delete_sheet(self.active),
            SheetIntent::EndRename { keep } => self.finish_rename(*keep),
            SheetIntent::NextSheet if len > 0 => self.select_sheet((self.active + 1) % len),
            SheetIntent::PreviousSheet if len > 0 => {
                self.select_sheet((self.active + len - 1) % len);
            },
            _ => {},
        }
    }

    pub fn report(&mut self, report: SheetReport) {
        match report {
            SheetReport::Moved { from, to } => self.move_sheet(from, to),
            SheetReport::Pasted(text) => self.paste(&text),
        }
    }

    // Why: a sheet's name as the tab shows it: its own, or the numbered
    // default in the reader's language.
    #[must_use]
    pub fn sheet_name(&self, index: usize) -> String {
        self.pages
            .get(index)
            .and_then(|p| p.name.clone())
            .unwrap_or_else(|| {
                W::SheetDefault.say(self.locale, &[("number", &(index + 1).to_string())])
            })
    }

    fn add_sheet(&mut self) {
        if !self.can_edit() {
            return;
        }
        let name = self.sheet_name(self.pages.len());
        self.edits.push(SheetEdit::AddSheet { name });
    }

    pub(crate) fn select_sheet(&mut self, index: usize) {
        if index >= self.pages.len() || index == self.active {
            return;
        }
        if self.editing.is_some() {
            self.commit(None);
        }
        self.active = index;
        self.selection = GridSelection::default();
        self.scroll = [0.0; 2];
        self.rev += 1;
        self.show_head();
    }

    pub(crate) fn move_sheet(&mut self, from: usize, to: usize) {
        if !self.can_edit() || from >= self.pages.len() || to >= self.pages.len() || from == to {
            return;
        }
        let page = self.pages.remove(from);
        let track = self.tracks.remove(from);
        self.renaming = None;
        self.edits.push(SheetEdit::MoveSheet {
            sheet: page.id.clone(),
            to,
        });
        self.pages.insert(to, page);
        self.tracks.insert(to, track);
        if self.active == from {
            self.active = to;
        } else if from < self.active && to >= self.active {
            self.active -= 1;
        } else if from > self.active && to <= self.active {
            self.active += 1;
        }
        self.resync();
    }

    fn delete_sheet(&mut self, index: usize) {
        if !self.can_edit() || self.pages.len() <= 1 || index >= self.pages.len() {
            return;
        }
        let page = self.pages.remove(index);
        self.tracks.remove(index);
        self.renaming = None;
        self.edits.push(SheetEdit::DeleteSheet { sheet: page.id });
        self.active = self.active.min(self.pages.len() - 1);
        self.selection = GridSelection::default();
        self.resync();
        self.show_head();
    }

    pub(crate) fn start_rename(&mut self, index: usize) {
        if !self.can_edit() {
            return;
        }
        let Some(id) = self.pages.get(index).map(|p| p.id.clone()) else {
            return;
        };
        let name = self.sheet_name(index);
        self.rename_field = TextEdit::new(name.clone());
        self.rename_field.set_caret(name.len());
        self.renaming = Some(id);
    }

    // Why: the rename names a sheet, not a place in the tab row, so a sheet
    // moved or deleted by a collaborator meanwhile never takes the new name by
    // mistake.
    pub(crate) fn finish_rename(&mut self, keep: bool) {
        let Some(id) = self.renaming.take() else {
            return;
        };
        let Some(index) = self.pages.iter().position(|p| p.id == id) else {
            return;
        };
        let name = self.rename_field.text.trim().to_owned();
        if !keep || name.is_empty() || name == self.sheet_name(index) {
            return;
        }
        let Some(page) = self.pages.get_mut(index) else {
            return;
        };
        page.name = Some(name.clone());
        self.edits.push(SheetEdit::RenameSheet { sheet: id, name });
        self.resync();
    }
}
