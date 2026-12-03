//! Input checks shared by the server and its clients.
//!
//! A client may run them before it sends a write; the server always runs
//! them again, so a refusal never depends on the client.

use super::language::is_language_code;
use super::space::NewKnowledgeSpace;
use super::variant::KnowledgeVariantWrite;

/// Why a knowledge write was refused before it reached the store.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum KnowledgeInputError {
    #[error("slug `{0}` must be lowercase letters, digits or `-`, starting with a letter or digit")]
    InvalidSlug(String),
    #[error("a name must be 1 to 200 characters")]
    InvalidName,
    #[error("`{0}` is not a language code")]
    InvalidLanguage(String),
    #[error("the default language `{0}` is not one of the space's languages")]
    DefaultLanguageMissing(String),
    #[error("a variant needs a title of at most 500 characters")]
    InvalidTitle,
    #[error("an icon must be 1 to 64 characters")]
    InvalidIcon,
    #[error("a grant subject must be 1 to 255 characters")]
    InvalidSubject,
}

const SPACE_SLUG_MAX: usize = 64;
const NAME_MAX: usize = 200;
const TITLE_MAX: usize = 500;

#[must_use]
pub fn is_space_slug(slug: &str) -> bool {
    is_slug(slug, SPACE_SLUG_MAX)
}

fn is_slug(slug: &str, max: usize) -> bool {
    let mut bytes = slug.bytes();
    bytes
        .next()
        .is_some_and(|first| first.is_ascii_lowercase() || first.is_ascii_digit())
        && bytes.all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        && slug.len() <= max
}

pub fn check_name(name: &str) -> Result<(), KnowledgeInputError> {
    let count = name.chars().count();
    if (1..=NAME_MAX).contains(&count) && !name.trim().is_empty() {
        Ok(())
    } else {
        Err(KnowledgeInputError::InvalidName)
    }
}

impl NewKnowledgeSpace {
    pub fn check(&self) -> Result<(), KnowledgeInputError> {
        if !is_space_slug(&self.slug) {
            return Err(KnowledgeInputError::InvalidSlug(self.slug.clone()));
        }
        check_name(&self.name)?;
        if let Some(bad) = self.langs.iter().find(|lang| !is_language_code(lang)) {
            return Err(KnowledgeInputError::InvalidLanguage(bad.clone()));
        }
        if !self.langs.contains(&self.default_lang) {
            return Err(KnowledgeInputError::DefaultLanguageMissing(
                self.default_lang.clone(),
            ));
        }
        Ok(())
    }
}

impl KnowledgeVariantWrite {
    pub fn check(&self) -> Result<(), KnowledgeInputError> {
        let count = self.title.chars().count();
        if self.title.trim().is_empty() || count > TITLE_MAX {
            return Err(KnowledgeInputError::InvalidTitle);
        }
        Ok(())
    }
}
