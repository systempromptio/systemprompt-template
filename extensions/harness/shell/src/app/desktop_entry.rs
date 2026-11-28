//! The freedesktop desktop entry that registers the app and its URL scheme,
//! and the `xdg-mime` calls that make it the scheme's handler.
//!
//! Pure text and paths: the Linux platform module writes what this renders
//! and runs the commands it names. The entry text is the template
//! `packaging/harness/linux/harness.desktop.in` with every value escaped by
//! the Desktop Entry Specification's rules.

use std::path::{Path, PathBuf};

const TEMPLATE: &str = include_str!("../../../../../packaging/harness/linux/harness.desktop.in");
const MARKER: char = '@';
const ICON_SIZE: &str = "256x256";

pub const XDG_MIME: &str = "xdg-mime";
pub const UPDATE_DATABASE: &str = "update-desktop-database";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DesktopEntry<'a> {
    pub name: &'a str,
    pub app_id: &'a str,
    pub scheme: &'a str,
    pub executable: &'a str,
}

impl DesktopEntry<'_> {
    #[must_use]
    pub fn render(&self) -> String {
        let exec = escape_string(&quote_argument(self.executable));
        let name = escape_string(self.name);
        let app_id = escape_string(self.app_id);
        let scheme = escape_string(self.scheme);
        let mut rendered = String::with_capacity(TEMPLATE.len() + exec.len());
        let mut rest = TEMPLATE;
        while let Some(start) = rest.find(MARKER) {
            let (before, from_marker) = rest.split_at(start);
            rendered.push_str(before);
            let after_marker = &from_marker[MARKER.len_utf8()..];
            let value = after_marker.find(MARKER).and_then(|end| {
                let key = &after_marker[..end];
                let value = match key {
                    "NAME" => Some(name.as_str()),
                    "EXEC" => Some(exec.as_str()),
                    "APP_ID" => Some(app_id.as_str()),
                    "SCHEME" => Some(scheme.as_str()),
                    _ => None,
                };
                value.map(|value| (value, &after_marker[end + MARKER.len_utf8()..]))
            });
            match value {
                Some((value, remainder)) => {
                    rendered.push_str(value);
                    rest = remainder;
                },
                None => {
                    rendered.push(MARKER);
                    rest = after_marker;
                },
            }
        }
        rendered.push_str(rest);
        rendered
    }

    #[must_use]
    pub fn file_name(&self) -> String {
        format!("{}.desktop", self.app_id)
    }

    #[must_use]
    pub fn scheme_mime(&self) -> String {
        format!("x-scheme-handler/{}", self.scheme)
    }

    #[must_use]
    pub fn entry_path(&self, data_dir: &Path) -> PathBuf {
        applications_dir(data_dir).join(self.file_name())
    }

    #[must_use]
    pub fn icon_path(&self, data_dir: &Path) -> PathBuf {
        data_dir
            .join("icons")
            .join("hicolor")
            .join(ICON_SIZE)
            .join("apps")
            .join(format!("{}.png", self.app_id))
    }

    #[must_use]
    pub fn query_arguments(&self) -> [String; 3] {
        ["query".to_owned(), "default".to_owned(), self.scheme_mime()]
    }

    #[must_use]
    pub fn default_arguments(&self) -> [String; 3] {
        ["default".to_owned(), self.file_name(), self.scheme_mime()]
    }

    #[must_use]
    pub fn is_handler(&self, query_output: &str) -> bool {
        query_output.trim() == self.file_name()
    }
}

#[must_use]
pub fn applications_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("applications")
}

#[must_use]
pub fn quote_argument(argument: &str) -> String {
    let mut quoted = String::with_capacity(argument.len() + 2);
    quoted.push('"');
    for character in argument.chars() {
        match character {
            '"' | '`' | '$' | '\\' => {
                quoted.push('\\');
                quoted.push(character);
            },
            '%' => quoted.push_str("%%"),
            _ => quoted.push(character),
        }
    }
    quoted.push('"');
    quoted
}

#[must_use]
pub fn escape_string(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for character in value.chars() {
        match character {
            '\\' => escaped.push_str("\\\\"),
            '\n' => escaped.push_str("\\n"),
            '\t' => escaped.push_str("\\t"),
            '\r' => escaped.push_str("\\r"),
            _ => escaped.push(character),
        }
    }
    escaped
}
