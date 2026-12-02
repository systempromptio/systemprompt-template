//! Undo and redo, kept by the model.
//!
//! They live in the model, not the field, so they survive the caret moving
//! to another block: each step is the operations that undo one edit, with
//! the carets either side of it; typing in one place is one step per word.

use super::doc::{EditDoc, KeyPos};
use super::kind::BlockKey;
use super::ops::EditOp;

/// Where typing last left off, so the next character joins its step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct TypedRun {
    pub(crate) block: BlockKey,
    pub(crate) cell: usize,
    pub(crate) start: usize,
    pub(crate) end: usize,
    pub(crate) spaced: bool,
}

impl TypedRun {
    // Why: the next characters join this step when typed in the same cell
    // right where it ended, and not as a new word after a space.
    const fn follows(self, next: Self) -> bool {
        let same_place = self.block.0 == next.block.0 && self.cell == next.cell;
        let contiguous = self.end == next.start;
        same_place && contiguous && (!self.spaced || next.spaced)
    }
}

/// One undoable step: groups of undo operations in the order they were
/// made (undone last first), and the carets before and after.
#[derive(Debug, Clone)]
pub(crate) struct Step {
    groups: Vec<Vec<EditOp>>,
    before: (KeyPos, KeyPos),
    after: (KeyPos, KeyPos),
    typing: Option<TypedRun>,
}

/// The undo and redo stacks, and the step being made.
#[derive(Debug, Clone, Default)]
pub(crate) struct EditHistory {
    undo: Vec<Step>,
    redo: Vec<Step>,
    making: Option<Vec<Vec<EditOp>>>,
}

const DEPTH: usize = 500;

impl EditDoc {
    fn carets(&self) -> (KeyPos, KeyPos) {
        (self.key_pos(self.anchor), self.key_pos(self.caret))
    }

    // Why: runs one operation as part of the step being made: applied to
    // the copy, sent to the outbox, its undo kept.
    pub(crate) fn run(&mut self, op: EditOp) -> bool {
        let Some(undo) = self.apply(&op) else {
            return false;
        };
        if let Some(groups) = self.history.making.as_mut() {
            groups.push(undo);
        }
        self.outbox.push(op);
        true
    }

    // Why: one user action as one step; `typing` lets a run of typed
    // characters in one place join the step before it.
    pub(crate) fn step(&mut self, typing: Option<TypedRun>, act: impl FnOnce(&mut Self)) {
        let before = self.carets();
        self.history.making = Some(Vec::new());
        act(self);
        let groups = self.history.making.take().unwrap_or_default();
        if groups.is_empty() {
            return;
        }
        let after = self.carets();
        self.history.redo.clear();
        if let (Some(now), Some(last)) = (typing, self.history.undo.last_mut())
            && let Some(prev) = last.typing
            && prev.follows(now)
        {
            last.groups.extend(groups);
            last.after = after;
            last.typing = Some(now);
            return;
        }
        self.history.undo.push(Step {
            groups,
            before,
            after,
            typing,
        });
        if self.history.undo.len() > DEPTH {
            self.history.undo.remove(0);
        }
    }

    // Why: a step ends where a caret moves or another kind of edit starts.
    pub(crate) fn seal(&mut self) {
        if let Some(last) = self.history.undo.last_mut() {
            last.typing = None;
        }
    }

    fn replay(&mut self, step: &Step) -> Vec<Vec<EditOp>> {
        let mut back = Vec::new();
        for group in step.groups.iter().rev() {
            let mut undo = Vec::new();
            for op in group {
                if let Some(u) = self.apply(op) {
                    undo.push(u);
                    self.outbox.push(op.clone());
                }
            }
            back.push(undo.into_iter().rev().flatten().collect());
        }
        back
    }

    #[must_use]
    pub const fn can_undo(&self) -> bool {
        !self.history.undo.is_empty()
    }

    #[must_use]
    pub const fn can_redo(&self) -> bool {
        !self.history.redo.is_empty()
    }

    pub fn undo(&mut self) -> bool {
        let Some(step) = self.history.undo.pop() else {
            return false;
        };
        let groups = self.replay(&step);
        self.anchor = self.resolve(step.before.0);
        self.caret = self.resolve(step.before.1);
        self.history.redo.push(Step {
            groups,
            before: step.before,
            after: step.after,
            typing: None,
        });
        true
    }

    pub fn redo(&mut self) -> bool {
        let Some(step) = self.history.redo.pop() else {
            return false;
        };
        let groups = self.replay(&step);
        self.anchor = self.resolve(step.after.0);
        self.caret = self.resolve(step.after.1);
        self.history.undo.push(Step {
            groups,
            before: step.before,
            after: step.after,
            typing: None,
        });
        true
    }
}
