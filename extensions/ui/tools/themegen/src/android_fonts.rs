//! The bundled fonts: each face whose first family has files under the
//! theme's fonts/ directory gets its .ttf files copied to font/ under
//! `lower_snake` names, a font-family resource, and its licence in raw/.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use systemprompt_theme_decl::ResolvedTheme;

use crate::android_res::{snake, xml_header};
use crate::android_type::Face;
use crate::error::Error;
use crate::web::Stamp;

const WEIGHTS: &[(&str, u16)] = &[
    ("Regular", 400),
    ("Medium", 500),
    ("SemiBold", 600),
    ("Bold", 700),
];
const LICENCE: &str = "OFL";

fn read(path: &Path) -> Result<Vec<u8>, Error> {
    fs::read(path).map_err(|source| Error::Io {
        path: path.to_owned(),
        source,
    })
}

// Why: a family is bundled when the theme directory holds it; any other
// family (a system stack, or a theme copied without its fonts) is drawn
// with the system family named in theme_type.xml.
fn bundled(dir: &Path, family: &str) -> Result<Vec<(String, u16, Vec<u8>)>, Error> {
    let mut files = Vec::new();
    for (suffix, weight) in WEIGHTS {
        let path = dir.join(format!("{family}-{suffix}.ttf"));
        if path.is_file() {
            let name = format!("theme_font_{}_{}", snake(family), snake(suffix));
            files.push((name, *weight, read(&path)?));
        }
    }
    Ok(files)
}

fn family_xml(stamp: &Stamp, faces: &[(String, u16, Vec<u8>)]) -> String {
    let mut out = xml_header(stamp);
    out.push_str("<font-family xmlns:android=\"http://schemas.android.com/apk/res/android\"\n    xmlns:tools=\"http://schemas.android.com/tools\"\n    tools:ignore=\"UnusedResources\">\n");
    for (name, weight, _) in faces {
        out.push_str(&format!(
            "    <font android:fontStyle=\"normal\" android:fontWeight=\"{weight}\" android:font=\"@font/{name}\" />\n"
        ));
    }
    out.push_str("</font-family>\n");
    out
}

pub(crate) fn font_files(
    theme: &ResolvedTheme,
    theme_root: &Path,
    stamp: &Stamp,
) -> Result<BTreeMap<String, Vec<u8>>, Error> {
    let mut files = BTreeMap::new();
    let mut licences = Vec::new();
    for face in Face::ALL {
        let Some(family) = face.stack(theme).first() else {
            continue;
        };
        let dir = theme_root.join("fonts").join(family);
        let faces = bundled(&dir, family)?;
        if faces.is_empty() {
            continue;
        }
        let licence = dir.join(LICENCE);
        if !licence.is_file() {
            return Err(Error::Licence(licence));
        }
        let raw = format!("theme_font_{}_ofl", snake(family));
        files.insert(format!("android/raw/{raw}.txt"), read(&licence)?);
        if !licences.contains(&raw) {
            licences.push(raw);
        }
        files.insert(
            format!("android/font/theme_font_{}.xml", face.name()),
            family_xml(stamp, &faces).into_bytes(),
        );
        for (name, _, bytes) in faces {
            files.insert(format!("android/font/{name}.ttf"), bytes);
        }
    }
    if !licences.is_empty() {
        files.insert(
            "android/raw/theme_keep.xml".to_owned(),
            keep_xml(stamp, &licences).into_bytes(),
        );
    }
    Ok(files)
}

// Why: the licences ship beside the fonts but no code reads them, so lint's
// UnusedResources would flag each one; tools:keep is the mark it honours.
fn keep_xml(stamp: &Stamp, raws: &[String]) -> String {
    let keep: Vec<String> = raws.iter().map(|raw| format!("@raw/{raw}")).collect();
    format!(
        "{}<resources xmlns:tools=\"http://schemas.android.com/tools\"\n    tools:keep=\"{}\" />\n",
        xml_header(stamp),
        keep.join(",")
    )
}

#[cfg(test)]
mod tests {
    use super::keep_xml;
    use crate::web::Stamp;

    #[test]
    fn the_keep_file_names_every_licence() {
        let stamp = Stamp {
            theme: "t".to_owned(),
            digest: "d".to_owned(),
        };
        let raws = ["theme_font_a_ofl".to_owned(), "theme_font_b_ofl".to_owned()];
        let xml = keep_xml(&stamp, &raws);
        assert!(xml.contains("digest: d"));
        assert!(xml.contains("tools:keep=\"@raw/theme_font_a_ofl,@raw/theme_font_b_ofl\""));
    }
}
