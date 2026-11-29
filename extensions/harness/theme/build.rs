//! Resolves and validates every embedded theme declaration at build time, so
//! a declaration that does not parse, resolve or meet its contrast table
//! fails the build instead of the app's start. Waived pairs pass.

use std::error::Error;
use std::path::PathBuf;
use std::{env, fs};

use systemprompt_theme::{ThemeDecl, resolve, validate};

// Keep in step with the include_str! paths in src/lib.rs.
const THEMES: [&str; 2] = ["systemprompt", "graphite"];

fn main() -> Result<(), Box<dyn Error>> {
    let root = PathBuf::from(env::var("CARGO_MANIFEST_DIR")?).join("../../ui/themes");
    for id in THEMES {
        let path = root.join(id).join("theme.json");
        println!("cargo:rerun-if-changed={}", path.display());
        let decl: ThemeDecl = serde_json::from_str(&fs::read_to_string(&path)?)?;
        let theme = resolve(&decl)?;
        if theme.id.as_str() != id {
            return Err(format!(
                "{}: id is {}, expected {id}",
                path.display(),
                theme.id.as_str()
            )
            .into());
        }
        let report = validate(&theme);
        if !report.is_clean() {
            let lines: Vec<String> = report.violations.iter().map(ToString::to_string).collect();
            return Err(format!("{}: {}", path.display(), lines.join("; ")).into());
        }
    }
    Ok(())
}
