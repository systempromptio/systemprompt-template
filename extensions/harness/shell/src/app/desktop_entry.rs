//! The freedesktop desktop entry for the app and its URL scheme.
//!
//! It covers the `xdg-mime` calls that claim the scheme, and the decisions
//! around them: the executable named, a system package's entry, and whether to
//! claim.
//!
//! Only [`write_if_changed`] touches the file system; the Linux platform
//! module gathers the inputs and runs the commands named here. The entry text
//! is `packaging/harness/linux/harness.desktop.in` with every value escaped
//! by the Desktop Entry Specification's rules.

use std::ffi::OsStr;
use std::io;
use std::path::{Path, PathBuf};

const TEMPLATE: &str = include_str!("../../../../../packaging/harness/linux/harness.desktop.in");
const MARKER: char = '@';
const ICON_SIZE: &str = "256x256";

pub const XDG_MIME: &str = "xdg-mime";
pub const UPDATE_DATABASE: &str = "update-desktop-database";
// Why: The suffix Linux appends to `/proc/self/exe` once the file was replaced.
pub const DELETED_SUFFIX: &str = " (deleted)";
// Why: The system data directories when `XDG_DATA_DIRS` is unset or empty.
pub const DEFAULT_SYSTEM_DATA_DIRS: &str = "/usr/local/share:/usr/share";

#[derive(Debug, thiserror::Error)]
pub enum EntryError {
    #[error("the URL scheme {0:?} is not an RFC 3986 scheme")]
    InvalidScheme(String),
    #[error("the app id {0:?} is not a reverse-DNS name")]
    InvalidAppId(String),
    #[error("the executable {0} was deleted after the app started")]
    DeletedExecutable(PathBuf),
    #[error("the executable path {0} is not UTF-8")]
    NotUtf8(PathBuf),
    #[error("writing {path}: {source}")]
    Write { path: PathBuf, source: io::Error },
}

/// What to do about the scheme's handler, from the `xdg-mime` query.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HandlerDecision {
    // Why: No handler is set: this entry becomes the default.
    Claim,
    // Why: This entry is already the default.
    AlreadyHandler,
    // Why: The user or another package chose a handler: it is left in place.
    OtherHandler,
    // Why: The query failed: nothing is changed.
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DesktopEntry<'a> {
    pub name: &'a str,
    pub app_id: &'a str,
    pub scheme: &'a str,
    pub executable: &'a str,
}

impl DesktopEntry<'_> {
    // Why: Checks the app id and scheme before any path or `MimeType` uses them.
    pub fn validate(&self) -> Result<(), EntryError> {
        validate_app_id(self.app_id)?;
        validate_scheme(self.scheme)
    }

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
            if let Some((value, remainder)) = value {
                rendered.push_str(value);
                rest = remainder;
            } else {
                rendered.push(MARKER);
                rest = after_marker;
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

    // Why: `query` is the query's output, `None` when it did not run or failed.
    #[must_use]
    pub fn handler_decision(&self, query: Option<&str>) -> HandlerDecision {
        match query.map(str::trim) {
            None => HandlerDecision::Unknown,
            Some("") => HandlerDecision::Claim,
            Some(handler) if handler == self.file_name() => HandlerDecision::AlreadyHandler,
            Some(_) => HandlerDecision::OtherHandler,
        }
    }

    // Why: The first system data directory, other than `data_dir`, holding an
    // entry with this entry's file name, as judged by `exists`.
    pub fn system_entry(
        &self,
        data_dir: &Path,
        system_dirs: &[PathBuf],
        exists: impl Fn(&Path) -> bool,
    ) -> Option<PathBuf> {
        system_dirs
            .iter()
            .filter(|dir| dir.as_path() != data_dir)
            .map(|dir| self.entry_path(dir))
            .find(|path| exists(path))
    }
}

// Why: RFC 3986: `ALPHA *( ALPHA / DIGIT / "+" / "-" / "." )`.
pub fn validate_scheme(scheme: &str) -> Result<(), EntryError> {
    let mut characters = scheme.chars();
    let valid = characters
        .next()
        .is_some_and(|first| first.is_ascii_alphabetic())
        && characters.all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'));
    valid
        .then_some(())
        .ok_or_else(|| EntryError::InvalidScheme(scheme.to_owned()))
}

// Why: Letters, digits, `.`, `_`, `-`; not empty, no `..`, no `.` at either
// end.
pub fn validate_app_id(app_id: &str) -> Result<(), EntryError> {
    let valid = !app_id.is_empty()
        && !app_id.starts_with('.')
        && !app_id.ends_with('.')
        && !app_id.contains("..")
        && app_id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'));
    valid
        .then_some(())
        .ok_or_else(|| EntryError::InvalidAppId(app_id.to_owned()))
}

// Why: The executable the entry names. `image` and `image_dir` are `APPIMAGE`
// and `APPDIR`: the image is named only when both are absolute and `current`
// lies under `image_dir`, so one inherited from another image's process is
// ignored. A `current` marked deleted is an error.
pub fn choose_executable(
    current: &Path,
    image: Option<&OsStr>,
    image_dir: Option<&OsStr>,
) -> Result<PathBuf, EntryError> {
    if current
        .as_os_str()
        .as_encoded_bytes()
        .ends_with(DELETED_SUFFIX.as_bytes())
    {
        return Err(EntryError::DeletedExecutable(current.to_path_buf()));
    }
    let image = image.map(Path::new).filter(|image| image.is_absolute());
    let image_dir = image_dir
        .map(Path::new)
        .filter(|dir| dir.is_absolute() && dir.parent().is_some());
    match (image, image_dir) {
        (Some(image), Some(dir)) if current.starts_with(dir) => Ok(image.to_path_buf()),
        _ => Ok(current.to_path_buf()),
    }
}

// Why: The absolute directories of `XDG_DATA_DIRS`, or the specification's
// default when it is unset or empty.
#[must_use]
pub fn system_data_dirs(value: Option<&OsStr>) -> Vec<PathBuf> {
    let value = value
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| OsStr::new(DEFAULT_SYSTEM_DATA_DIRS));
    std::env::split_paths(value)
        .filter(|dir| dir.is_absolute())
        .collect()
}

// Why: a reader never sees a half-written file: `content` goes to a
// temporary file in the created parent that is moved over `path`, and an
// unchanged `path` is not written at all. True when it wrote.
pub fn write_if_changed(path: &Path, content: &[u8]) -> Result<bool, EntryError> {
    if std::fs::read(path).is_ok_and(|existing| existing == content) {
        return Ok(false);
    }
    let failed = |source| EntryError::Write {
        path: path.to_path_buf(),
        source,
    };
    let (Some(parent), Some(name)) = (path.parent(), path.file_name()) else {
        return Err(failed(io::Error::new(
            io::ErrorKind::InvalidInput,
            "the path names no file",
        )));
    };
    std::fs::create_dir_all(parent).map_err(failed)?;
    let temporary = parent.join(format!(
        ".{}.{}.tmp",
        name.to_string_lossy(),
        std::process::id()
    ));
    let written =
        std::fs::write(&temporary, content).and_then(|()| std::fs::rename(&temporary, path));
    if let Err(source) = written {
        // Why: discard-ok: the write error is reported; the temporary may not exist.
        drop(std::fs::remove_file(&temporary));
        return Err(failed(source));
    }
    Ok(true)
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
