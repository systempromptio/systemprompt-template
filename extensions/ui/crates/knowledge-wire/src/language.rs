//! Language codes of knowledge variants.

#[must_use]
pub fn is_language_code(code: &str) -> bool {
    let mut parts = code.splitn(2, ['_', '-']);
    let base = parts.next().unwrap_or_default();
    let base_ok = (2..=3).contains(&base.len()) && base.bytes().all(|b| b.is_ascii_lowercase());
    base_ok
        && parts.all(|rest| {
            (2..=8).contains(&rest.len()) && rest.bytes().all(|b| b.is_ascii_alphanumeric())
        })
}
