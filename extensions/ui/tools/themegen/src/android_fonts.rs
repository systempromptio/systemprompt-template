//! The bundled fonts: each face whose first family has files under the
//! theme's fonts/ directory gets its .ttf files copied to font/ under
//! lower_snake names, a font-family resource, and its licence in raw/.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use systemprompt_theme::ResolvedTheme;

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

pub fn font_files(
    theme: &ResolvedTheme,
    theme_root: &Path,
    stamp: &Stamp,
) -> Result<BTreeMap<String, Vec<u8>>, Error> {
    let mut files = BTreeMap::new();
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
        files.insert(
            format!("android/raw/theme_font_{}_ofl.txt", snake(family)),
            read(&licence)?,
        );
        files.insert(
            format!("android/font/theme_font_{}.xml", face.name()),
            family_xml(stamp, &faces).into_bytes(),
        );
        for (name, _, bytes) in faces {
            files.insert(format!("android/font/{name}.ttf"), bytes);
        }
    }
    Ok(files)
}
