//! Core writes a person named in a comment as `@[label](user:id)`; a
//! comment shows it as `@label`.

const OPEN: &str = "@[";
const MIDDLE: &str = "](user:";

fn token(rest: &str) -> Option<(&str, usize)> {
    let inner = rest.strip_prefix(OPEN)?;
    let close = inner.find(MIDDLE)?;
    let label = inner.get(..close)?;
    let after = inner.get(close + MIDDLE.len()..)?;
    let end = after.find(')')?;
    Some((label, OPEN.len() + close + MIDDLE.len() + end + 1))
}

#[must_use]
pub(crate) fn mention_text(body: &str) -> String {
    let mut out = String::with_capacity(body.len());
    let mut rest = body;
    while let Some(at) = rest.find(OPEN) {
        let (before, from) = rest.split_at(at);
        out.push_str(before);
        if let Some((label, used)) = token(from) {
            out.push('@');
            out.push_str(label);
            rest = from.get(used..).unwrap_or_default();
        } else {
            out.push_str(OPEN);
            rest = from.get(OPEN.len()..).unwrap_or_default();
        }
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::mention_text;

    #[test]
    fn a_mention_token_reads_as_its_label() {
        assert_eq!(
            mention_text("ask @[Ana Lee](user:u-1) and @[Bram](user:u-2)."),
            "ask @Ana Lee and @Bram."
        );
    }

    #[test]
    fn text_that_only_looks_like_a_token_is_kept() {
        assert_eq!(mention_text("a @[note] here"), "a @[note] here");
        assert_eq!(mention_text("plain"), "plain");
    }
}
