//! Where each web name is written, read from `placement.list`.

use std::collections::BTreeSet;

use crate::error::Error;

const SOURCE: &str = include_str!("placement.list");

/// One web token file and the names it lists, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct WebFile {
    pub path: String,
    pub names: Vec<String>,
}

/// A layout constant and the file that defines it today.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct LayoutName {
    pub name: String,
    pub file: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Placement {
    pub files: Vec<WebFile>,
    pub fallback: String,
    pub layout: Vec<LayoutName>,
}

impl Placement {
    pub(crate) fn load() -> Result<Self, Error> {
        Self::parse(SOURCE)
    }

    pub(crate) fn layout_set(&self) -> BTreeSet<&str> {
        self.layout
            .iter()
            .map(|entry| entry.name.as_str())
            .collect()
    }

    pub(crate) fn parse(text: &str) -> Result<Self, Error> {
        enum Section {
            None,
            File,
            Fallback,
            Layout,
        }
        let mut section = Section::None;
        let mut files: Vec<WebFile> = Vec::new();
        let mut fallback = None;
        let mut layout = Vec::new();
        for (index, raw) in text.lines().enumerate() {
            let line = raw.trim();
            let at = index + 1;
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
                section = match name {
                    "unplaced" => Section::Fallback,
                    "layout" => Section::Layout,
                    path => {
                        files.push(WebFile {
                            path: path.to_owned(),
                            names: Vec::new(),
                        });
                        Section::File
                    },
                };
                continue;
            }
            match section {
                Section::None => {
                    return Err(Error::Placement {
                        line: at,
                        message: "a name before any section",
                    });
                },
                Section::File => {
                    if let Some(file) = files.last_mut() {
                        file.names.push(line.to_owned());
                    }
                },
                Section::Fallback => fallback = Some(line.to_owned()),
                Section::Layout => {
                    let (name, file) = line.split_once(' ').ok_or(Error::Placement {
                        line: at,
                        message: "a layout line is a name and a file",
                    })?;
                    layout.push(LayoutName {
                        name: name.to_owned(),
                        file: file.trim().to_owned(),
                    });
                },
            }
        }
        let fallback = fallback.ok_or(Error::Placement {
            line: 0,
            message: "no [unplaced] file",
        })?;
        Ok(Self {
            files,
            fallback,
            layout,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sections_keep_their_order() -> Result<(), Error> {
        let placement = Placement::parse(
            "# note\n[b.css]\n--z\n--a\n[a.css]\n--m\n[unplaced]\nb.css\n[layout]\n--w a.css\n",
        )?;
        assert_eq!(placement.files[0].path, "b.css");
        assert_eq!(placement.files[0].names, ["--z", "--a"]);
        assert_eq!(placement.files[1].path, "a.css");
        assert_eq!(placement.fallback, "b.css");
        assert_eq!(placement.layout[0].file, "a.css");
        Ok(())
    }

    #[test]
    fn the_shipped_list_parses() -> Result<(), Error> {
        let placement = Placement::load()?;
        assert_ne!(placement.files.len(), 0);
        let layout = placement.layout_set();
        let leaked = placement
            .files
            .iter()
            .flat_map(|file| &file.names)
            .any(|name| layout.contains(name.as_str()));
        assert!(!leaked, "a layout name is placed in a token file");
        Ok(())
    }
}
