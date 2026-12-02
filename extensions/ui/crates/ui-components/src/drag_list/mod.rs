//! The order of a drag-to-reorder list: a drag drops an item at a new index
//! and a keyboard move (Alt with an arrow) shifts it one place, clamped to
//! the ends.

mod item;
mod state;
mod strings;
mod view;

pub use item::DragItem;
pub use state::{DragState, landing};
pub use view::{Axis, DragList};

#[cfg(test)]
mod tests;
#[cfg(test)]
mod view_tests;

pub fn move_item<T>(items: &mut Vec<T>, from: usize, to: usize) -> bool {
    if from >= items.len() || to >= items.len() {
        return false;
    }
    let item = items.remove(from);
    items.insert(to, item);
    true
}

pub fn step<T>(items: &mut Vec<T>, from: usize, later: bool) -> Option<usize> {
    let to = if later {
        from.checked_add(1).filter(|to| *to < items.len())?
    } else {
        from.checked_sub(1)?
    };
    move_item(items, from, to).then_some(to)
}
