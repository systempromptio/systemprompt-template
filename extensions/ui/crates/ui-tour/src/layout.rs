//! Where a subject's keyed parts are drawn, and how a layout rule names one
//! of them. The rules themselves are in `rules`.

use crate::error::RuleViolation;

// Why: layout rounds to device pixels at scale 2, so edges agree to half a
// point.
pub const TOLERANCE: f32 = 0.5;

/// What the tour records of one keyed element:
///
/// the keys of its keyed ancestors and its own, its box `[x, y, w, h]` in
/// points, the part of it its ancestors' clips leave visible and, for text, its
/// font size and whether truncation cut it.
///
/// `scrolls_x` marks a sideways scroll viewport and `accent` a fill in the
/// theme's accent colour, a status mark (see `is_status_mark`) never counting.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Geometry {
    pub chain: Vec<String>,
    pub rect: [f32; 4],
    pub visible: [f32; 4],
    pub text_size: Option<f32>,
    pub text_cut: bool,
    pub scrolls_x: bool,
    pub accent: bool,
}

/// Largest side of a status mark, in points: the dot of `StatusDot` and the
/// sidebar's waiting dot are 6 to 8.
const MARK_MAX: f32 = 12.0;

/// A small fully round fill: a status mark, not a control. A dot may take the
/// accent in a brand whose status tone is the accent, and it is still not a
/// primary action, so `one_primary` does not count it.
pub fn is_status_mark(rect: [f32; 4], radius: f32) -> bool {
    let [_, _, w, h] = rect;
    w > 0.0 && h > 0.0 && w.max(h) <= MARK_MAX && radius >= w.min(h) / 2.0 - TOLERANCE
}

fn ends_with(chain: &[String], parts: &[&str]) -> bool {
    chain.len() >= parts.len()
        && chain[chain.len() - parts.len()..]
            .iter()
            .zip(parts)
            .all(|(a, b)| a == b)
}

// Why: named as a tree node is: the whole key first, else the run of keyed
// ancestors the name gives, and it must pick out exactly one element.
pub fn one<'a>(geometry: &'a [Geometry], name: &str) -> Result<&'a Geometry, RuleViolation> {
    let whole: Vec<&Geometry> = geometry
        .iter()
        .filter(|g| g.chain.last().is_some_and(|k| k == name))
        .collect();
    let hits = if whole.is_empty() {
        let parts: Vec<&str> = name.split('/').collect();
        geometry
            .iter()
            .filter(|g| ends_with(&g.chain, &parts))
            .collect()
    } else {
        whole
    };
    match hits.as_slice() {
        [g] => Ok(g),
        [] => Err(RuleViolation::new(format!(
            "layout: no element named {name:?}"
        ))),
        _ => Err(RuleViolation::new(format!(
            "layout: {name:?} names more than one element"
        ))),
    }
}

// Why: `within` narrows a rule to one container's keyed descendants; with
// no container every element counts.
pub fn inside<'a>(
    geometry: &'a [Geometry],
    within: Option<&str>,
) -> Result<Vec<&'a Geometry>, RuleViolation> {
    let Some(name) = within else {
        return Ok(geometry.iter().collect());
    };
    let outer = &one(geometry, name)?.chain;
    Ok(geometry
        .iter()
        .filter(|g| g.chain.len() > outer.len() && g.chain.starts_with(outer))
        .collect())
}

// Why: a row is a keyed child of the list itself, not any keyed descendant.
pub fn children<'a>(
    geometry: &'a [Geometry],
    list: &str,
) -> Result<Vec<&'a Geometry>, RuleViolation> {
    let outer = &one(geometry, list)?.chain;
    Ok(geometry
        .iter()
        .filter(|g| g.chain.len() == outer.len() + 1 && g.chain.starts_with(outer))
        .collect())
}

pub fn size(geometry: &[Geometry], key: &str) -> Result<f32, RuleViolation> {
    one(geometry, key)?
        .text_size
        .ok_or_else(|| RuleViolation::new(format!("layout: {key:?} holds no text")))
}
