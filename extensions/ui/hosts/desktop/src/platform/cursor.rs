//! NF-05: pointer shapes when the system has no cursor theme.
//!
//! On Linux a Wayland client draws its own pointer from an `XCursor` theme
//! unless the compositor offers `wp_cursor_shape_v1`; with neither (a bare
//! WSL image has no theme) the pointer has no shape at all. An X11 server
//! always has its core cursor font, so the host's fallback is to run over X11
//! when no theme can be found ([`super::display`]). Windows and macOS draw
//! system cursors and need nothing here.

use std::path::{Path, PathBuf};

// Why: The cursor every theme must have for the pointer to show at all.
const ARROWS: [&str; 2] = ["default", "left_ptr"];
// Why: `Inherits=` chains in real themes are two or three deep.
const MAX_DEPTH: usize = 8;

fn search_path(env: &dyn Fn(&str) -> Option<String>) -> Vec<PathBuf> {
    if let Some(path) = env("XCURSOR_PATH").filter(|p| !p.is_empty()) {
        return std::env::split_paths(&path).collect();
    }
    let home = env("HOME").map(PathBuf::from);
    let data_home = env("XDG_DATA_HOME")
        .filter(|p| !p.is_empty())
        .map(PathBuf::from)
        .or_else(|| home.as_ref().map(|h| h.join(".local/share")));
    let data_dirs = env("XDG_DATA_DIRS")
        .filter(|p| !p.is_empty())
        .unwrap_or_else(|| "/usr/local/share:/usr/share".to_owned());
    let mut dirs: Vec<PathBuf> = data_home.into_iter().map(|d| d.join("icons")).collect();
    dirs.extend(home.map(|h| h.join(".icons")));
    dirs.extend(std::env::split_paths(&data_dirs).map(|d| d.join("icons")));
    dirs.push(PathBuf::from("/usr/share/pixmaps"));
    dirs
}

fn inherits(index: &Path) -> Vec<String> {
    let Ok(text) = std::fs::read_to_string(index) else {
        return Vec::new();
    };
    text.lines()
        .filter_map(|line| line.trim().strip_prefix("Inherits="))
        .flat_map(|list| list.split([',', ';']))
        .map(|name| name.trim().to_owned())
        .filter(|name| !name.is_empty())
        .collect()
}

fn theme_has_arrow(dirs: &[PathBuf], theme: &str, depth: usize) -> bool {
    if depth > MAX_DEPTH {
        return false;
    }
    let roots: Vec<PathBuf> = dirs
        .iter()
        .map(|d| d.join(theme))
        .filter(|d| d.is_dir())
        .collect();
    if roots.iter().any(|root| {
        ARROWS
            .iter()
            .any(|arrow| root.join("cursors").join(arrow).exists())
    }) {
        return true;
    }
    roots
        .iter()
        .flat_map(|root| inherits(&root.join("index.theme")))
        .filter(|parent| parent != theme)
        .any(|parent| theme_has_arrow(dirs, &parent, depth + 1))
}

pub(super) fn theme_found() -> bool {
    let env = |key: &str| std::env::var(key).ok();
    let dirs = search_path(&env);
    let theme = env("XCURSOR_THEME")
        .filter(|t| !t.is_empty())
        .unwrap_or_else(|| "default".to_owned());
    theme_has_arrow(&dirs, &theme, 0)
}

pub(super) fn report() {
    if !cfg!(target_os = "linux") || theme_found() {
        return;
    }
    if super::display::on_wayland() {
        tracing::error!(
            "no XCursor theme is installed and there is no X11 display to fall back to: \
             the pointer may have no shape unless the compositor draws it; install a cursor theme \
             (adwaita-icon-theme) or set XCURSOR_THEME"
        );
    } else {
        tracing::info!(
            "no XCursor theme is installed; the X server's core cursors draw the pointer"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xcursor_path_overrides_every_other_directory() {
        let dirs = [PathBuf::from("/a"), PathBuf::from("/b")];
        let joined = std::env::join_paths(&dirs)
            .expect("joinable paths")
            .into_string()
            .expect("utf-8 paths");
        let env = |key: &str| (key == "XCURSOR_PATH").then(|| joined.clone());
        assert_eq!(search_path(&env), dirs);
    }

    #[test]
    fn a_theme_is_found_through_its_inherits_chain() {
        let root = std::env::temp_dir().join(format!("harness-cursor-{}", std::process::id()));
        let default = root.join("default");
        let real = root.join("Real/cursors");
        std::fs::create_dir_all(&default).expect("default theme dir");
        std::fs::create_dir_all(&real).expect("real theme dir");
        std::fs::write(default.join("index.theme"), "[Icon Theme]\nInherits=Real\n")
            .expect("index");
        assert!(!theme_has_arrow(std::slice::from_ref(&root), "default", 0));
        std::fs::write(real.join("left_ptr"), b"").expect("arrow");
        assert!(theme_has_arrow(std::slice::from_ref(&root), "default", 0));
        std::fs::remove_dir_all(&root).expect("clean up");
    }
}
