//! The sidebar foot's words in Dutch.

use super::FootWords;

#[must_use]
pub(super) const fn text(key: FootWords) -> &'static str {
    match key {
        FootWords::StatusPill => "Voet van de zijbalk",
        FootWords::Install => "Update installeren",
        FootWords::Downloading => "Update wordt gedownload",
        FootWords::Connected => "Verbonden",
        FootWords::Canary => "Canary",
        FootWords::Dev => "Dev",
        FootWords::PreviewWithheld => "De statussimulator is er alleen in dev- en canary-builds",
    }
}
