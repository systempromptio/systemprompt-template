//! Known failures: one assertion of one expectation (a layout rule, or the
//! Tab order as `focus_order`) that fails today,
//! listed in `tour/KNOWN.tsv` with the date it was found, the lane that owns
//! the fix and what fails. The tour checks every other assertion as usual,
//! checks a listed one on its own, and fails once a listed one passes in
//! every cell it ran in, so the list only shrinks. scripts/check-tour-ledger.sh
//! checks the list's shape without a build.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use systemprompt_ui_tour::Rule;

pub(super) const FILE: &str = "KNOWN.tsv";

// Why: the name a listed Tab order takes in the rule column.
pub(super) const FOCUS_ORDER: &str = "focus_order";

/// One listed failure: the expectation (`<group>/<id>[.<size>]`) and the
/// rule within it, by kind and the node it names (`min_size`,
/// `not_truncated@greeting`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct ListedFailure {
    pub expect: String,
    pub rule: String,
}

// Why: a rule is named by its kind and the node or container it names, in
// the order scripts/check-tour-ledger.sh reads them from the JSON: within,
// list, node, opener.
pub(super) fn rule_id(rule: &Rule) -> String {
    let (kind, target): (&str, Option<&str>) = match rule {
        Rule::AlignedStart(r) => ("aligned_start", Some(&r.node)),
        Rule::Below(r) => ("below", Some(&r.node)),
        Rule::Inset(r) => ("inset", Some(&r.node)),
        Rule::InViewport(r) => ("in_viewport", Some(&r.node)),
        Rule::LargerText(r) => ("larger_text", Some(&r.node)),
        Rule::MinSize(r) => ("min_size", r.within.as_deref()),
        Rule::RowHeight(r) => ("row_height", Some(&r.list)),
        Rule::RowsVisible(r) => ("rows_visible", Some(&r.list)),
        Rule::NotTruncated(r) => ("not_truncated", r.within.as_deref()),
        Rule::NoOverflow(r) => ("no_overflow", r.within.as_deref()),
        Rule::OnePrimary(_) => ("one_primary", None),
        Rule::Focused(r) => ("focused", Some(&r.node)),
        Rule::FocusTrapped(r) => ("focus_trapped", Some(&r.within)),
        Rule::FocusRestored(r) => ("focus_restored", Some(&r.opener)),
    };
    target.map_or_else(|| kind.to_owned(), |t| format!("{kind}@{t}"))
}

// Why: a missing list is an empty one; a malformed line is the ledger
// gate's to report, so the tour reads only the two fields it needs.
pub(super) fn load(dir: &Path) -> BTreeMap<ListedFailure, String> {
    let Ok(text) = fs::read_to_string(dir.join(FILE)) else {
        return BTreeMap::new();
    };
    text.lines()
        .skip(1)
        .filter_map(|line| {
            let mut f = line.split('\t');
            let (expect, rule) = (f.next()?, f.next()?);
            let entry = ListedFailure {
                expect: expect.to_owned(),
                rule: rule.to_owned(),
            };
            Some((entry, line.to_owned()))
        })
        .collect()
}
