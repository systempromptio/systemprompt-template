//! A theme file on disk loads through the same function as the embedded ones.

mod common;

use systemprompt_ui_theme::source::{ThemeDecl, digest};
use systemprompt_ui_theme::{Embedded, ThemeError, UiTheme};

fn scratch(name: &str, body: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("ui-theme-load-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("create a scratch directory");
    let path = dir.join(name);
    std::fs::write(&path, body).expect("write the theme file");
    path
}

#[test]
fn a_file_loads_to_the_same_tokens_as_the_embedded_theme() {
    for brand in Embedded::ALL {
        let path = scratch(&format!("{}.json", brand.id()), brand.declaration());
        let loaded = UiTheme::load(&path).expect("the file loads");
        let embedded = UiTheme::embedded(brand);
        assert_eq!(loaded.digest(), embedded.digest());
        assert_eq!(loaded.families(), embedded.families());
        for dark in [false, true] {
            assert_eq!(
                common::render(loaded.tokens(dark)),
                common::render(embedded.tokens(dark))
            );
        }
    }
}

#[test]
fn the_digest_is_cores_digest_of_the_declaration() {
    for brand in Embedded::ALL {
        let decl: ThemeDecl = serde_json::from_str(brand.declaration()).expect("parses");
        assert_eq!(UiTheme::embedded(brand).digest(), digest(&decl));
    }
}

#[test]
fn a_broken_file_is_an_error_not_a_panic() {
    let missing = std::env::temp_dir().join("ui-theme-load-missing/none.json");
    assert!(matches!(
        UiTheme::load(&missing),
        Err(ThemeError::Read { .. })
    ));
    let path = scratch("broken.json", "{\"schema\": 1}");
    assert!(matches!(UiTheme::load(&path), Err(ThemeError::Parse(_))));
}
