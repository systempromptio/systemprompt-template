//! Shared by the theme tests: where the files are, and a reader for the
//! `--sp-*` custom properties a token stylesheet declares.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use systemprompt_theme::ThemeDecl;

pub(crate) fn themes_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../themes")
}

pub(crate) fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..")
}

pub(crate) fn read(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

pub(crate) fn load_theme(id: &str) -> Result<ThemeDecl, String> {
    let path = themes_dir().join(id).join("theme.json");
    serde_json::from_str(&read(&path)?).map_err(|e| format!("{}: {e}", path.display()))
}

// Why: Layout constants are not theme data (z-index layers, breakpoints,
// density, widths, the header height); the hand-written layout file
// keeps them, so neither the alias table nor the site parity covers them.
pub(crate) fn is_layout_constant(name: &str) -> bool {
    const FIXED: [&str; 8] = [
        "--sp-card-border-width",
        "--sp-container-max",
        "--sp-gutter",
        "--sp-header-height",
        "--sp-scrollbar-width",
        "--sp-sidebar-left-width",
        "--sp-sidebar-right-width",
        "--sp-table-cell-max",
    ];
    ["--sp-z-", "--sp-bp-", "--sp-density-"]
        .iter()
        .any(|prefix| name.starts_with(prefix))
        || FIXED.contains(&name)
}

// Why: One `--sp-*` declaration and the selectors (and at-rules) around it.
pub(crate) struct Declaration {
    pub context: String,
    pub name: String,
    pub value: String,
}

fn strip_comments(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find("/*") {
        out.push_str(&rest[..start]);
        rest = rest[start + 2..]
            .find("*/")
            .map_or("", |end| &rest[start + 2 + end + 2..]);
    }
    out.push_str(rest);
    out
}

fn push_declaration(stack: &[String], text: &str, out: &mut Vec<Declaration>) {
    let text = text.trim();
    let Some((name, value)) = text.split_once(':') else {
        return;
    };
    let name = name.trim();
    let is_custom = name.strip_prefix("--sp-").is_some_and(|rest| {
        !rest.is_empty()
            && rest
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
    });
    if is_custom {
        out.push(Declaration {
            context: stack.join(" > "),
            name: name.to_owned(),
            value: value.split_whitespace().collect::<Vec<_>>().join(" "),
        });
    }
}

// Why: Every `--sp-*` declaration in a stylesheet, in source order.
pub(crate) fn declarations(text: &str) -> Vec<Declaration> {
    let text = strip_comments(text);
    let mut stack = Vec::new();
    let mut buffer = String::new();
    let mut out = Vec::new();
    for ch in text.chars() {
        match ch {
            '{' => {
                stack.push(buffer.trim().to_owned());
                buffer.clear();
            },
            '}' => {
                push_declaration(&stack, &buffer, &mut out);
                stack.pop();
                buffer.clear();
            },
            ';' => {
                push_declaration(&stack, &buffer, &mut out);
                buffer.clear();
            },
            _ => buffer.push(ch),
        }
    }
    out
}

// Why: The template's token stylesheets: the sets the alias table must cover.
#[expect(
    clippy::case_sensitive_file_extension_comparisons,
    reason = "the generated file names are lower-case"
)]
pub(crate) fn template_token_files() -> Result<Vec<PathBuf>, String> {
    let css = repo_root().join("storage/files/css");
    let mut files: Vec<PathBuf> = ["tokens.css", "variables.css", "page-tokens.css"]
        .iter()
        .map(|name| css.join("core").join(name))
        .collect();
    let admin = css.join("admin");
    let mut admin_files = Vec::new();
    for entry in fs::read_dir(&admin).map_err(|e| format!("{}: {e}", admin.display()))? {
        let path = entry.map_err(|e| e.to_string())?.path();
        let is_token = path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.starts_with("01-tokens-") && name.ends_with(".css"));
        if is_token {
            admin_files.push(path);
        }
    }
    admin_files.sort();
    files.extend(admin_files);
    Ok(files)
}

// Why: The site's token stylesheets, copied into `tests/site`, in load order.
pub(crate) fn site_token_files() -> Vec<PathBuf> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/site");
    [
        "tokens-primitives.css",
        "tokens.css",
        "page-tokens.css",
        "fonts.css",
    ]
    .iter()
    .map(|name| dir.join(name))
    .collect()
}

// Why: The site's custom properties: the `:root` value and, where the site
// overrides it, the `[data-theme="dark"]` value. A later file wins.
pub(crate) struct SiteTokens {
    pub root: BTreeMap<String, String>,
    pub dark: BTreeMap<String, String>,
}

impl SiteTokens {
    pub(crate) fn load() -> Result<Self, String> {
        let mut root = BTreeMap::new();
        let mut dark = BTreeMap::new();
        for path in site_token_files() {
            for declaration in declarations(&read(&path)?) {
                let map = if declaration.context.contains("data-theme=\"dark\"") {
                    &mut dark
                } else {
                    &mut root
                };
                map.insert(declaration.name, declaration.value);
            }
        }
        Ok(Self { root, dark })
    }

    pub(crate) fn names(&self) -> impl Iterator<Item = &String> {
        self.root.keys().chain(
            self.dark
                .keys()
                .filter(|name| !self.root.contains_key(*name)),
        )
    }

    fn lookup(&self, name: &str, dark: bool) -> Option<&String> {
        if dark {
            self.dark.get(name).or_else(|| self.root.get(name))
        } else {
            self.root.get(name)
        }
    }

    // Why: The value with every `var()` and `light-dark()` replaced, as the
    // browser computes it in one scheme.
    pub(crate) fn computed(&self, name: &str, dark: bool) -> Result<String, String> {
        let mut text = self
            .lookup(name, dark)
            .ok_or_else(|| format!("{name} is not a site token"))?
            .clone();
        for _ in 0..64 {
            let Some(next) = self.substitute_once(&text, dark)? else {
                return Ok(text);
            };
            text = next;
        }
        Err(format!("{name}: references do not settle"))
    }

    fn substitute_once(&self, text: &str, dark: bool) -> Result<Option<String>, String> {
        let found = ["var(", "light-dark("]
            .iter()
            .filter_map(|function| text.find(function).map(|at| (at, *function)))
            .min();
        let Some((at, function)) = found else {
            return Ok(None);
        };
        let open = at + function.len();
        let close = matching_paren(text, open).ok_or_else(|| format!("unbalanced: {text}"))?;
        let body = &text[open..close];
        let replacement = if function == "var(" {
            self.lookup(body.trim(), dark)
                .ok_or_else(|| format!("{} is not a site token", body.trim()))?
                .clone()
        } else {
            let (light, other) =
                split_top_comma(body).ok_or_else(|| format!("light-dark({body})"))?;
            if dark { other } else { light }.trim().to_owned()
        };
        Ok(Some(format!(
            "{}{replacement}{}",
            &text[..at],
            &text[close + 1..]
        )))
    }
}

fn matching_paren(text: &str, open: usize) -> Option<usize> {
    let mut depth = 1usize;
    for (offset, ch) in text[open..].char_indices() {
        match ch {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    return Some(open + offset);
                }
            },
            _ => {},
        }
    }
    None
}

fn split_top_comma(body: &str) -> Option<(&str, &str)> {
    let mut depth = 0usize;
    for (at, ch) in body.char_indices() {
        match ch {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => return Some((&body[..at], &body[at + 1..])),
            _ => {},
        }
    }
    None
}
