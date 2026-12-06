//! A document's text as paragraphs: an instance-rendered page read as its
//! words, and text split at blank lines.

// Why: a page the instance rendered (an office document) shown as its
// words: each block element ends a paragraph and the markup is dropped.
pub(super) fn page_text(html: &str) -> String {
    let mut out = String::with_capacity(html.len() / 2);
    let mut tag = String::new();
    let mut inside = false;
    for c in html.chars() {
        match (inside, c) {
            (false, '<') => {
                inside = true;
                tag.clear();
            },
            (true, '>') => {
                inside = false;
                let name = tag
                    .trim_start_matches('/')
                    .split(|c: char| c.is_whitespace() || c == '/')
                    .next()
                    .unwrap_or_default()
                    .to_ascii_lowercase();
                if matches!(
                    name.as_str(),
                    "p" | "div" | "br" | "li" | "tr" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6"
                ) {
                    out.push_str("\n\n");
                }
            },
            (true, c) => tag.push(c),
            (false, c) => out.push(c),
        }
    }
    out.replace("&nbsp;", " ")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&amp;", "&")
}

pub(super) fn paragraphs(text: &str) -> Vec<String> {
    text.split("\n\n")
        .map(str::to_owned)
        .filter(|p| !p.trim().is_empty())
        .collect()
}
