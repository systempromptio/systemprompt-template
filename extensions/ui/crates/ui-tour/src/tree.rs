//! Names for the keyed nodes of an accessibility tree.
//!
//! A key Rune repeats inside components (a dialog's `close`, a listbox's
//! `option0`) names no one node on a page that holds two of them, so a node is
//! named by the shortest run of keyed ancestors, joined with `/`, that no other
//! node ends with: `confirm-dialog/close` beside `saved/close`.

// JSON: the accessibility tree is the toolkit's own JSON dump, walked here.
use serde_json::Value;

/// One keyed node and the keys of its keyed ancestors, outermost first.
#[derive(Debug)]
pub struct Keyed<'a> {
    pub chain: Vec<&'a str>,
    pub node: &'a Value,
}

pub fn key(node: &Value) -> Option<&str> {
    node.get("key").and_then(Value::as_str)
}

fn walk<'a>(node: &'a Value, above: &[&'a str], out: &mut Vec<Keyed<'a>>) {
    let mut chain = above.to_vec();
    if let Some(k) = key(node) {
        chain.push(k);
        out.push(Keyed {
            chain: chain.clone(),
            node,
        });
    }
    for child in node
        .get("children")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        walk(child, &chain, out);
    }
}

pub fn keyed(tree: &Value) -> Vec<Keyed<'_>> {
    let mut out = Vec::new();
    walk(tree, &[], &mut out);
    out
}

fn ends_with(chain: &[&str], parts: &[&str]) -> bool {
    chain.len() >= parts.len() && chain[chain.len() - parts.len()..] == *parts
}

impl Keyed<'_> {
    // Why: None when another node has the very same chain; such a node is
    // told apart only by position, which an expectation does not pin.
    pub fn name(&self, all: &[Keyed<'_>]) -> Option<String> {
        (1..=self.chain.len()).find_map(|n| {
            let parts = &self.chain[self.chain.len() - n..];
            let hits = all.iter().filter(|k| ends_with(&k.chain, parts)).count();
            (hits == 1).then(|| parts.join("/"))
        })
    }
}

// Why: a name picks out a node only when exactly one matches; a key that
// itself holds a `/` (a link keyed by its address) is tried whole first.
pub fn lookup<'a>(all: &[Keyed<'a>], name: &str) -> Option<&'a Value> {
    let mut whole = all.iter().filter(|k| k.chain.last() == Some(&name));
    if let (Some(first), None) = (whole.next(), whole.next()) {
        return Some(first.node);
    }
    let parts: Vec<&str> = name.split('/').collect();
    let mut hits = all.iter().filter(|k| ends_with(&k.chain, &parts));
    let first = hits.next()?;
    hits.next().is_none().then_some(first.node)
}
