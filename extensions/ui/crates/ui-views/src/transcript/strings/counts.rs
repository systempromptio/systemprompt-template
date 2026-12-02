//! The transcript's counts in words: a reply's tokens, exact and short.

#[must_use]
pub(crate) fn thousands_of_tokens(n: u64) -> String {
    format!("{}k tokens", n / 1_000)
}

#[must_use]
pub fn tokens(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    if n == 1 {
        format!("{out} token")
    } else {
        format!("{out} tokens")
    }
}
