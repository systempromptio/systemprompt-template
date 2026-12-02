//! The Linux desktop entry as text and the rules it is written by: the
//! Desktop Entry Specification's quoting of the `Exec` key and escaping of
//! string values, the app id and scheme a file name and a MIME type may
//! carry, the executable to name when the app runs from an `AppImage`, and
//! when the link scheme is claimed. Pure, so every rule is tested without a
//! desktop session; `linux.rs` does the writing.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use super::Identity;

const TEMPLATE: &str = include_str!("../../../../../../packaging/harness/linux/harness.desktop.in");
pub(super) const XDG_MIME: &str = "xdg-mime";
const DELETED: &str = " (deleted)";

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub(super) enum EntryError {
    #[error("{0:?} is not a reverse DNS app id")]
    InvalidAppId(String),
    #[error("{0:?} is not a URL scheme")]
    InvalidScheme(String),
    #[error("the executable {0} was deleted after it started")]
    DeletedExecutable(PathBuf),
}

// Why: What `xdg-mime query default` said about the scheme.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum HandlerDecision {
    Claim,
    AlreadyHandler,
    OtherHandler,
    Unknown,
}

// Why: A desktop entry string value: backslash and the control characters the
// specification names as escapes.
pub(super) fn escape_string(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for c in value.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            other => out.push(other),
        }
    }
    out
}

// Why: One `Exec` argument: in double quotes with the double quote, the
// backtick, the dollar sign and the backslash escaped, and `%` doubled so no
// field code is read.
pub(super) fn quote_argument(argument: &str) -> String {
    let mut quoted = String::from('"');
    for c in argument.chars() {
        if matches!(c, '"' | '`' | '$' | '\\') {
            quoted.push('\\');
        }
        quoted.push(c);
    }
    quoted.push('"');
    quoted.replace('%', "%%")
}

// Why: RFC 3986: a letter, then letters, digits, `+`, `-` or `.`.
pub(super) fn validate_scheme(scheme: &str) -> Result<(), EntryError> {
    let mut chars = scheme.chars();
    let first = chars.next().is_some_and(|c| c.is_ascii_alphabetic());
    if first && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.')) {
        Ok(())
    } else {
        Err(EntryError::InvalidScheme(scheme.to_owned()))
    }
}

// Why: the id names files, so it is dot-separated non-empty labels of
// letters, digits, `-` and `_`: no path separator, no `..`.
pub(super) fn validate_app_id(app_id: &str) -> Result<(), EntryError> {
    let label = |l: &str| {
        !l.is_empty()
            && l.chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
    };
    if app_id.split('.').all(label) {
        Ok(())
    } else {
        Err(EntryError::InvalidAppId(app_id.to_owned()))
    }
}

// Why: The executable the entry names: the AppImage when this process runs from
// its own mount (`APPIMAGE`, with `APPDIR` the mount the executable is
// inside), else the executable itself.
pub(super) fn choose_executable(
    current: &Path,
    image: Option<&OsStr>,
    dir: Option<&OsStr>,
) -> Result<PathBuf, EntryError> {
    if current.to_string_lossy().ends_with(DELETED) {
        return Err(EntryError::DeletedExecutable(current.to_path_buf()));
    }
    let image = image.map(Path::new).filter(|p| p.is_absolute());
    let dir = dir
        .map(Path::new)
        .filter(|d| d.is_absolute() && d.parent().is_some());
    match (image, dir) {
        (Some(image), Some(dir)) if current.starts_with(dir) => Ok(image.to_path_buf()),
        _ => Ok(current.to_path_buf()),
    }
}

// Why: `XDG_DATA_DIRS`, its default when unset or empty, absolute entries only.
pub(super) fn system_data_dirs(value: Option<&OsStr>) -> Vec<PathBuf> {
    let value = value
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| OsStr::new("/usr/local/share:/usr/share"));
    std::env::split_paths(value)
        .filter(|p| p.is_absolute())
        .collect()
}

pub(super) fn applications_dir(data: &Path) -> PathBuf {
    data.join("applications")
}

#[derive(Debug, Clone, Copy)]
pub(super) struct DesktopEntry<'a> {
    pub(super) name: &'a str,
    pub(super) app_id: &'a str,
    pub(super) scheme: &'a str,
    pub(super) executable: &'a str,
}

impl<'a> DesktopEntry<'a> {
    pub(super) const fn of(identity: &'a Identity, executable: &'a str) -> Self {
        Self {
            name: identity.display_name(),
            app_id: identity.app_id(),
            scheme: identity.scheme(),
            executable,
        }
    }

    pub(super) fn validate(&self) -> Result<(), EntryError> {
        validate_app_id(self.app_id)?;
        validate_scheme(self.scheme)
    }

    fn file_name(&self) -> String {
        format!("{}.desktop", self.app_id)
    }

    fn mime(&self) -> String {
        format!("x-scheme-handler/{}", self.scheme)
    }

    // Why: each placeholder is filled once, on the template's text only, so a
    // value that spells a placeholder (a path holding `@SCHEME@`) stays as is.
    pub(super) fn render(&self) -> String {
        let exec = escape_string(&quote_argument(self.executable));
        let name = escape_string(&self.name.replace(['\n', '\r'], " "));
        let mut out = String::new();
        for line in TEMPLATE.lines().filter(|line| !line.starts_with('#')) {
            let mut rest = line;
            while let Some((before, after)) = rest.split_once('@') {
                out.push_str(before);
                let Some((key, tail)) = after.split_once('@') else {
                    out.push('@');
                    rest = after;
                    continue;
                };
                match key {
                    "NAME" => out.push_str(&name),
                    "EXEC" => out.push_str(&exec),
                    "APP_ID" => out.push_str(self.app_id),
                    "SCHEME" => out.push_str(self.scheme),
                    other => {
                        out.push('@');
                        out.push_str(other);
                        out.push('@');
                    },
                }
                rest = tail;
            }
            out.push_str(rest);
            out.push('\n');
        }
        out
    }

    pub(super) fn entry_path(&self, data: &Path) -> PathBuf {
        applications_dir(data).join(self.file_name())
    }

    pub(super) fn icon_path(&self, data: &Path) -> PathBuf {
        data.join(format!("icons/hicolor/256x256/apps/{}.png", self.app_id))
    }

    // Why: A system package's entry of the same name, outside the user's own data
    // directory.
    pub(super) fn system_entry(
        &self,
        data: &Path,
        dirs: &[PathBuf],
        exists: impl Fn(&Path) -> bool,
    ) -> Option<PathBuf> {
        dirs.iter()
            .filter(|dir| dir.as_path() != data)
            .map(|dir| applications_dir(dir).join(self.file_name()))
            .find(|path| exists(path))
    }

    pub(super) fn query_arguments(&self) -> [String; 3] {
        ["query".to_owned(), "default".to_owned(), self.mime()]
    }

    pub(super) fn default_arguments(&self) -> [String; 3] {
        ["default".to_owned(), self.file_name(), self.mime()]
    }

    // Why: a handler the user or another package chose is theirs; the scheme
    // is claimed only when `xdg-mime` names none.
    pub(super) fn handler_decision(&self, answer: Option<&str>) -> HandlerDecision {
        match answer.map(str::trim) {
            None => HandlerDecision::Unknown,
            Some("") => HandlerDecision::Claim,
            Some(handler) if handler == self.file_name() => HandlerDecision::AlreadyHandler,
            Some(_) => HandlerDecision::OtherHandler,
        }
    }
}

pub(super) fn write_if_changed(path: &Path, bytes: &[u8]) -> std::io::Result<bool> {
    if std::fs::read(path).is_ok_and(|old| old == bytes) {
        return Ok(false);
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, bytes)?;
    Ok(true)
}

#[cfg(test)]
#[path = "desktop_entry_tests.rs"]
mod tests;
