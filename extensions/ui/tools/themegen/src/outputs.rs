//! Every generated file for one theme, and the two things done with them:
//! write them, or compare them with the files on disk.

use std::fs;
use std::path::{Path, PathBuf};

use systemprompt_theme::{ResolvedTheme, ThemeDecl, css_table, resolve, theme_schema};

use crate::args::Args;
use crate::error::Error;
use crate::mobile::mobile_files;
use crate::placement::Placement;
use crate::web::{Stamp, layout_names_json, web_files};

/// A file themegen owns and the exact bytes it should hold: text for the
/// token files, the copied font and licence files as they are.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Output {
    pub path: PathBuf,
    pub contents: Vec<u8>,
}

#[derive(Debug, Clone)]
pub(crate) struct OutputSet {
    pub files: Vec<Output>,
    pub unplaced: Vec<String>,
}

fn read(path: &Path) -> Result<String, Error> {
    fs::read_to_string(path).map_err(|source| Error::Io {
        path: path.to_owned(),
        source,
    })
}

fn load(path: &Path) -> Result<(ThemeDecl, ResolvedTheme), Error> {
    let decl: ThemeDecl = serde_json::from_str(&read(path)?).map_err(|source| Error::Json {
        path: path.to_owned(),
        source,
    })?;
    let theme = resolve(&decl).map_err(|source| Error::Resolve {
        path: path.to_owned(),
        source,
    })?;
    Ok((decl, theme))
}

pub(crate) fn theme_digests(dir: &Path) -> Result<Vec<(String, String)>, Error> {
    let entries = fs::read_dir(dir).map_err(|source| Error::Io {
        path: dir.to_owned(),
        source,
    })?;
    let mut paths = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|source| Error::Io {
            path: dir.to_owned(),
            source,
        })?;
        let path = entry.path().join("theme.json");
        if path.is_file() {
            paths.push(path);
        }
    }
    paths.sort();
    paths
        .iter()
        .map(|path| load(path).map(|(_, theme)| (theme.id.as_str().to_owned(), theme.digest)))
        .collect()
}

pub(crate) fn generate(args: &Args) -> Result<OutputSet, Error> {
    let path = args.theme_dir.join(&args.theme).join("theme.json");
    if !path.is_file() {
        return Err(Error::NoTheme {
            id: args.theme.clone(),
            dir: args.theme_dir.clone(),
        });
    }
    let (_, theme) = load(&path)?;
    let rows = css_table(&theme).map_err(|source| Error::Resolve {
        path: path.clone(),
        source,
    })?;
    let stamp = Stamp {
        theme: theme.id.as_str().to_owned(),
        digest: theme.digest.clone(),
    };
    let placement = Placement::load()?;
    let (web, unplaced) = web_files(&rows, &placement, &stamp);
    let mut files: Vec<Output> = web
        .into_iter()
        .map(|(rel, text)| Output {
            path: args.web_root.join(rel),
            contents: text.into_bytes(),
        })
        .collect();
    files.push(Output {
        path: args.out_root.join("LAYOUT-NAMES.json"),
        contents: layout_names_json(&placement).into_bytes(),
    });
    files.extend(
        mobile_files(&theme, &args.theme_dir.join(&args.theme), &stamp)?
            .into_iter()
            .map(|(rel, contents)| Output {
                path: args.out_root.join(rel),
                contents,
            }),
    );
    let schema = serde_json::to_string_pretty(&theme_schema()).map_err(|source| Error::Json {
        path: args.theme_dir.join("theme.schema.json"),
        source,
    })?;
    files.push(Output {
        path: args.theme_dir.join("theme.schema.json"),
        contents: (schema + "\n").into_bytes(),
    });
    Ok(OutputSet { files, unplaced })
}

pub(crate) fn write_all(files: &[Output]) -> Result<(), Error> {
    for output in files {
        if let Some(parent) = output.path.parent() {
            fs::create_dir_all(parent).map_err(|source| Error::Io {
                path: parent.to_owned(),
                source,
            })?;
        }
        fs::write(&output.path, &output.contents).map_err(|source| Error::Io {
            path: output.path.clone(),
            source,
        })?;
    }
    Ok(())
}

pub(crate) fn first_difference(want: &str, have: &str) -> usize {
    let mut want_lines = want.split_inclusive('\n');
    let mut have_lines = have.split_inclusive('\n');
    let mut line = 1;
    loop {
        match (want_lines.next(), have_lines.next()) {
            (None, None) => return line,
            (a, b) if a != b => return line,
            _ => line += 1,
        }
    }
}

pub(crate) fn check_all(files: &[Output]) -> Result<Vec<String>, Error> {
    let mut found = Vec::new();
    for output in files {
        let shown = output.path.display();
        match fs::read(&output.path) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                found.push(format!("{shown}: missing"));
            },
            Err(source) => {
                return Err(Error::Io {
                    path: output.path.clone(),
                    source,
                });
            },
            Ok(bytes) if bytes == output.contents => {},
            Ok(bytes) => match (
                std::str::from_utf8(&output.contents),
                std::str::from_utf8(&bytes),
            ) {
                (Ok(want), Ok(have)) => {
                    let line = first_difference(want, have);
                    found.push(format!("{shown}: differs from regeneration at line {line}"));
                },
                _ => found.push(format!("{shown}: differs from its source bytes")),
            },
        }
    }
    Ok(found)
}

#[cfg(test)]
#[path = "outputs_tests.rs"]
mod tests;
