//! The model of a list-of-rows editor (list, servers, variables): add up to a
//! maximum, remove, the names more than one row holds, and variable names
//! written in capitals.

mod strings;
mod view;

pub use view::{EditorRow, EditorRowKind, FieldAccess, RowEditor, RowEvents};

#[cfg(test)]
pub(crate) mod harness;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod view_tests;

/// A named row: a server, a variable or a list item.
pub trait Named {
    fn name(&self) -> &str;
}

/// Why an add was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refused {
    Full,
}

/// Rows under an optional maximum.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RowList<T> {
    rows: Vec<T>,
    max: Option<usize>,
}

impl<T> RowList<T> {
    pub const fn new(rows: Vec<T>, max: Option<usize>) -> Self {
        Self { rows, max }
    }

    #[must_use]
    pub fn rows(&self) -> &[T] {
        &self.rows
    }

    #[must_use]
    pub fn can_add(&self) -> bool {
        self.max.is_none_or(|max| self.rows.len() < max)
    }

    pub fn add(&mut self, row: T) -> Result<(), Refused> {
        if !self.can_add() {
            return Err(Refused::Full);
        }
        self.rows.push(row);
        Ok(())
    }

    pub fn remove(&mut self, index: usize) -> Option<T> {
        (index < self.rows.len()).then(|| self.rows.remove(index))
    }

    pub fn row_mut(&mut self, index: usize) -> Option<&mut T> {
        self.rows.get_mut(index)
    }
}

impl<T: Named> RowList<T> {
    #[must_use]
    pub fn repeated(&self) -> Vec<String> {
        let mut seen: Vec<&str> = Vec::new();
        let mut twice: Vec<String> = Vec::new();
        for name in self.rows.iter().map(Named::name).filter(|n| !n.is_empty()) {
            if seen.contains(&name) {
                if !twice.iter().any(|t| t == name) {
                    twice.push(name.to_owned());
                }
            } else {
                seen.push(name);
            }
        }
        twice
    }
}

// Why: for each name in order, whether another row holds it too; a blank
// name is never repeated.
#[must_use]
pub fn repeated_flags(names: &[&str]) -> Vec<bool> {
    names
        .iter()
        .map(|name| !name.is_empty() && names.iter().filter(|n| *n == name).count() > 1)
        .collect()
}

#[must_use]
pub fn variable_name(typed: &str) -> String {
    typed.to_uppercase()
}
