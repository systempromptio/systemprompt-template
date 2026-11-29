//! Resolves every embedded theme declaration at build time, so a declaration
//! that does not parse or resolve fails the build instead of the app's start.

use std::error::Error;
use std::path::PathBuf;
use std::{env, fs};

use systemprompt_theme::{ThemeDecl, resolve};

// Keep in step with the include_str! paths in src/lib.rs.
const THEMES: [&str; 2] = ["systemprompt", "graphite"];

fn main() -> Result<(), Box<dyn Error>> {
    let root = PathBuf::from(env::var("CARGO_MANIFEST_DIR")?).join("../../ui/themes");
    for id in THEMES {
        let path = root.join(id).join("theme.json");
        println!("cargo:rerun-if-changed={}", path.display());
        let decl: ThemeDecl = serde_json::from_str(&fs::read_to_string(&path)?)
            .map_err(|err| format!("{}: {err}", path.display()))?;
        let theme = resolve(&decl).map_err(|err| format!("{}: {err}", path.display()))?;
        if theme.id.as_str() != id {
            return Err(format!(
                "{}: id is {}, expected {id}",
                path.display(),
                theme.id.as_str()
            )
            .into());
        }
    }
    Ok(())
}
