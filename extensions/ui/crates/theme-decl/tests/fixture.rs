//! The complete fixture theme, authored in OKLCH, that resolves and validates
//! clean.

use systemprompt_theme_decl::ThemeDecl;

pub(crate) const FIXTURE: &str = include_str!("fixture.json");

pub(crate) fn fixture() -> ThemeDecl {
    serde_json::from_str(FIXTURE).expect("the fixture theme parses")
}

pub(crate) fn fixture_value() -> serde_json::Value {
    serde_json::from_str(FIXTURE).expect("the fixture theme is JSON")
}

pub(crate) fn from_value(value: serde_json::Value) -> Result<ThemeDecl, serde_json::Error> {
    serde_json::from_value(value)
}
