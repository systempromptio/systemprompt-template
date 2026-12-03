//! Which tools leave the row for the More menu at a given width.

use super::{Priority, ToolItem, ToolbarProps};
use crate::size_class::SizeClass;
use crate::theme::Tokens;

// Why: a text menu trigger's width in body-text ems, a short style name
// and its chevron.
const MENU_EMS: f32 = 8.0;

/// One entry's drawn width and whether it may overflow.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Slot {
    pub width: f32,
    pub low: bool,
}

struct Pitch {
    gap: f32,
    divider: f32,
    more: f32,
}

fn total(shape: &[Vec<Slot>], gone: &[(usize, usize)], p: &Pitch) -> f32 {
    let mut sum = 0.0;
    let mut groups = 0.0;
    for (g, slots) in shape.iter().enumerate() {
        let mut width = 0.0;
        let mut count = 0.0;
        for (i, slot) in slots.iter().enumerate() {
            if !gone.contains(&(g, i)) {
                width += slot.width;
                count += 1.0;
            }
        }
        if count < 1.0 {
            continue;
        }
        groups += 1.0;
        sum += p.gap.mul_add(count - 1.0, width);
    }
    if groups >= 1.0 {
        sum = p.divider.mul_add(groups - 1.0, sum);
    }
    sum
}

/// The `(group, entry)` indices that move to the More menu so the rest fit
/// in `room`, low priority entries taken from the end first.
#[must_use]
pub fn hidden(
    shape: &[Vec<Slot>],
    room: f32,
    gap: f32,
    divider: f32,
    more: f32,
) -> Vec<(usize, usize)> {
    let p = Pitch { gap, divider, more };
    let mut gone = Vec::new();
    if total(shape, &gone, &p) <= room {
        return gone;
    }
    let low = shape
        .iter()
        .enumerate()
        .rev()
        .flat_map(|(g, slots)| {
            slots
                .iter()
                .enumerate()
                .rev()
                .filter(|(_, s)| s.low)
                .map(move |(i, _)| (g, i))
        })
        .collect::<Vec<_>>();
    for at in low {
        gone.push(at);
        if total(shape, &gone, &p) + p.gap + p.more <= room {
            break;
        }
    }
    gone
}

impl<I: Clone + 'static> ToolbarProps<I> {
    pub(super) fn shape(&self, t: &Tokens, size: SizeClass) -> Vec<Vec<Slot>> {
        let tool = size.hit_target(t);
        let menu = t.kit.ty.ui.size * MENU_EMS;
        self.groups
            .iter()
            .map(|g| {
                g.items
                    .iter()
                    .map(|item| match item {
                        ToolItem::Tool(entry) => Slot {
                            width: tool,
                            low: entry.priority == Priority::Low,
                        },
                        ToolItem::Menu(_) => Slot {
                            width: menu,
                            low: false,
                        },
                    })
                    .collect()
            })
            .collect()
    }

    /// The entries the More menu takes at the width given to `fit`.
    #[must_use]
    pub fn overflow(&self, t: &Tokens) -> Vec<(usize, usize)> {
        let Some((width, size)) = self.fit else {
            return Vec::new();
        };
        let s = &t.layout.space;
        let room = s.sm.mul_add(-2.0, width);
        let divider = s.xs.mul_add(2.0, crate::layout::edge(t));
        hidden(
            &self.shape(t, size),
            room,
            s.xxs,
            divider,
            size.hit_target(t),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::{Slot, hidden};

    const W: f32 = 10.0;

    fn tools(lows: &[bool]) -> Vec<Slot> {
        lows.iter().map(|&low| Slot { width: W, low }).collect()
    }

    #[test]
    fn everything_stays_when_the_row_is_wide_enough() {
        let shape = vec![tools(&[true, true]), tools(&[false])];
        assert_eq!(hidden(&shape, 100.0, 1.0, 2.0, W).len(), 0);
    }

    #[test]
    fn low_tools_leave_from_the_end_until_the_rest_and_more_fit() {
        let shape = vec![tools(&[false, true]), tools(&[true, true])];
        let gone = hidden(&shape, 35.0, 1.0, 2.0, W);
        assert_eq!(gone, vec![(1, 1), (1, 0)]);
    }

    #[test]
    fn high_priority_tools_never_leave() {
        let shape = vec![tools(&[false, false, false])];
        assert_eq!(hidden(&shape, 5.0, 1.0, 2.0, W).len(), 0);
    }
}
