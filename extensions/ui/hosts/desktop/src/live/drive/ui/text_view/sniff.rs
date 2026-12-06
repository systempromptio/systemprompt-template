//! Which renderer a text document gets: by its format, its type, and the
//! extension of its name when what uploaded it typed it as anything.

pub(super) const CAP: usize = 2 * 1024 * 1024;

const TEXT: &[&str] = &[
    "txt", "json", "yaml", "yml", "xml", "csv", "tsv", "log", "ini", "toml", "env", "py", "ts",
    "tsx", "js", "sh", "sql", "css", "go", "rs", "java", "php", "rb",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Textual {
    Text,
    Sniff,
}

fn extension(name: &str) -> Option<String> {
    let (stem, ext) = name.rsplit_once('.')?;
    (!ext.is_empty() && !ext.contains(' ') && (!stem.is_empty() || ext == "env"))
        .then(|| ext.to_ascii_lowercase())
}

fn base(mime: &str) -> String {
    mime.split(';')
        .next()
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase()
}

fn textual_type(mime: &str) -> bool {
    let m = base(mime);
    (m.starts_with("text/") && m != "text/html" && m != "text/markdown")
        || m.ends_with("/json")
        || m.ends_with("+json")
        || m.ends_with("yaml")
        || m.ends_with("/xml")
        || m.ends_with("+xml") && !m.starts_with("image/")
}

fn own_viewer(format: &str, mime: &str) -> bool {
    let m = base(mime);
    matches!(
        format,
        "html" | "markdown" | "docx" | "odt" | "xlsx" | "ods" | "pptx" | "odp" | "pdf"
    ) || ["image/", "audio/", "video/"]
        .iter()
        .any(|p| m.starts_with(p))
        || m == "application/pdf"
        || m == "application/zip"
        || m.starts_with("application/vnd.")
}

#[must_use]
pub(super) fn textual(name: &str, mime: &str, format: &str) -> Option<Textual> {
    if format == "text" || format == "json" || textual_type(mime) {
        return Some(Textual::Text);
    }
    if own_viewer(format, mime) {
        return None;
    }
    match extension(name) {
        Some(ext) if TEXT.contains(&ext.as_str()) => Some(Textual::Text),
        _ => Some(Textual::Sniff),
    }
}

#[must_use]
pub(super) fn json_by_name(name: &str) -> bool {
    extension(name).as_deref() == Some("json")
}

#[must_use]
pub(super) fn numbered(text: &str) -> String {
    let body = text.strip_suffix('\n').unwrap_or(text);
    let lines: Vec<&str> = body.split('\n').collect();
    let width = lines.len().to_string().len();
    lines
        .iter()
        .enumerate()
        .map(|(i, line)| format!("{:>width$}  {line}", i + 1))
        .collect::<Vec<_>>()
        .join("\n")
}
