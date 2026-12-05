//! N8, popups behave and rows never overlap. A popup (a menu, a tooltip, or
//! a listbox or dialog that paints above its siblings) stays inside the
//! window; a menu or listbox popup sits against the control marked open
//! (`expanded`) and does not cover it. Rune records no anchor, so the open
//! control is the nearest evidence of what opened it. In every list the rows
//! do not overlap, and a row's texts stay within its height, so one row's
//! name is never drawn over the row above.

use super::TOLERANCE;
use crate::capture::Capture;
use crate::drawn::{Drawn, ancestors, name, within};
use crate::error::RuleViolation;

const LISTS: &[&str] = &[
    "list", "listbox", "menu", "tree", "grid", "table", "rowgroup",
];
const ROWS: &[&str] = &["listitem", "option", "menuitem", "treeitem", "row"];
const ANCHORED: &[&str] = &["menu", "listbox"];
// Why: a popup sits a few points off its opener; past this it floats free.
const GAP: f32 = 12.0;

fn popup(d: &Drawn) -> bool {
    matches!(d.role.as_str(), "menu" | "tooltip")
        || (d.raised && matches!(d.role.as_str(), "listbox" | "dialog"))
}

fn overlap(a: [f32; 4], b: [f32; 4]) -> (f32, f32) {
    let w = (a[0] + a[2]).min(b[0] + b[2]) - a[0].max(b[0]);
    let h = (a[1] + a[3]).min(b[1] + b[3]) - a[1].max(b[1]);
    (w, h)
}

fn rows_of(all: &[Drawn], list: usize) -> Vec<usize> {
    (0..all.len())
        .filter(|&i| ROWS.contains(&all[i].role.as_str()))
        .filter(|&i| {
            ancestors(all, i)
                .find(|(_, a)| LISTS.contains(&a.role.as_str()))
                .is_some_and(|(l, _)| l == list)
        })
        .filter(|&i| all[i].rect[2] > 0.0 && all[i].rect[3] > 0.0)
        .collect()
}

// Why: a list's first row held at the top edge of a clipping viewport while
// the list's own top has scrolled above that edge is a sticky header; it
// covers the rows scrolled beneath it by design (amended N8).
fn pinned(all: &[Drawn], list: usize, row: usize) -> bool {
    let top = all[row].rect[1];
    ancestors(all, list).any(|(_, port)| {
        port.clips
            && (top - port.rect[1]).abs() <= TOLERANCE
            && all[list].rect[1] + TOLERANCE < port.rect[1]
    })
}

pub(super) fn rows(all: &[Drawn]) -> Result<(), RuleViolation> {
    for list in (0..all.len()).filter(|&i| LISTS.contains(&all[i].role.as_str())) {
        let rows = rows_of(all, list);
        for (n, &a) in rows.iter().enumerate() {
            let below = if n == 0 && pinned(all, list, a) {
                &[][..]
            } else {
                &rows[n + 1..]
            };
            for &b in below {
                let (w, h) = overlap(all[a].rect, all[b].rect);
                if w > TOLERANCE && h > TOLERANCE {
                    return Err(RuleViolation::new(format!(
                        "rows {:?} and {:?} of {:?} overlap by {h} points",
                        name(&all[a]),
                        name(&all[b]),
                        name(&all[list])
                    )));
                }
            }
            let [_, top, _, height] = all[a].rect;
            let text = all.iter().enumerate().find(|&(t, d)| {
                d.text.is_some()
                    && within(all, t, a)
                    && (d.rect[1] + TOLERANCE < top
                        || d.rect[1] + d.rect[3] > top + height + TOLERANCE)
            });
            if let Some((_, d)) = text {
                return Err(RuleViolation::new(format!(
                    "the text {:?} spills out of its row {:?}",
                    name(d),
                    name(&all[a])
                )));
            }
        }
    }
    Ok(())
}

fn anchored(p: [f32; 4], o: [f32; 4]) -> bool {
    let (w, h) = overlap(p, o);
    let below = p[1] - (o[1] + o[3]);
    let above = o[1] - (p[1] + p[3]);
    let right = p[0] - (o[0] + o[2]);
    let left = o[0] - (p[0] + p[2]);
    let near = |gap: f32| (-TOLERANCE..=GAP).contains(&gap);
    (w > 0.0 && (near(below) || near(above))) || (h > 0.0 && (near(right) || near(left)))
}

fn distance(p: [f32; 4], o: [f32; 4]) -> f32 {
    let dx = (p[0] + p[2] / 2.0) - (o[0] + o[2] / 2.0);
    let dy = (p[1] + p[3] / 2.0) - (o[1] + o[3] / 2.0);
    dx.hypot(dy)
}

pub(super) fn popups(all: &[Drawn], viewport: (f32, f32)) -> Result<(), RuleViolation> {
    let (vw, vh) = viewport;
    for (i, p) in all.iter().enumerate() {
        if !popup(p) || ancestors(all, i).any(|(_, a)| popup(a)) {
            continue;
        }
        let [left, top, width, height] = p.rect;
        if left + TOLERANCE < 0.0
            || top + TOLERANCE < 0.0
            || left + width > vw + TOLERANCE
            || top + height > vh + TOLERANCE
        {
            return Err(RuleViolation::new(format!(
                "the {} {:?} at {left}, {top}, {width} by {height} leaves the {vw} by {vh} window",
                p.role,
                name(p)
            )));
        }
        // Why: a list inside a modal dialog (the model picker at Regular and
        // Wide, amended N5) belongs to the dialog, which floats free.
        if !ANCHORED.contains(&p.role.as_str())
            || ancestors(all, i).any(|(_, a)| a.role == "dialog")
        {
            continue;
        }
        let opener = all
            .iter()
            .enumerate()
            .filter(|&(j, o)| o.expanded == Some(true) && j != i && !within(all, j, i))
            .map(|(_, o)| o)
            .min_by(|a, b| distance(p.rect, a.rect).total_cmp(&distance(p.rect, b.rect)));
        let Some(o) = opener else {
            return Err(RuleViolation::new(format!(
                "the {} {:?} is open but no control is marked expanded",
                p.role,
                name(p)
            )));
        };
        let (cw, ch) = overlap(p.rect, o.rect);
        if cw > TOLERANCE && ch > TOLERANCE {
            return Err(RuleViolation::new(format!(
                "the {} {:?} covers its opener {:?}",
                p.role,
                name(p),
                name(o)
            )));
        }
        if !anchored(p.rect, o.rect) {
            return Err(RuleViolation::new(format!(
                "the {} {:?} is not against its opener {:?}",
                p.role,
                name(p),
                name(o)
            )));
        }
    }
    Ok(())
}

pub(super) fn check(got: &Capture) -> Result<(), RuleViolation> {
    rows(&got.drawn)?;
    popups(&got.drawn, got.viewport)
}
