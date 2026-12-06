//! An invitation sent from the person's own mail client.
//!
//! The instance sends no mail, so the panel builds a `mailto:` to one plain
//! address, with the subject and body percent-encoded and line breaks as CRLF
//! (RFC 6068), and the host opens it with the system. What the person writes
//! can add no recipient and no header.

use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::model::MadeInvite;
use super::strings::ShareWords as W;

// Why: mail clients and systems cut longer `mailto:` URLs, some silently.
const LONGEST_SUBJECT: usize = 300;
const LONGEST_BODY: usize = 4000;
const HEX: &[u8; 16] = b"0123456789ABCDEF";

const fn local_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '.' | '\'' | '_' | '+' | '-')
}

fn label(part: &str) -> bool {
    let bytes = part.as_bytes();
    match (bytes.first(), bytes.last()) {
        (Some(first), Some(last)) => {
            first.is_ascii_alphanumeric()
                && last.is_ascii_alphanumeric()
                && bytes
                    .iter()
                    .all(|b| b.is_ascii_alphanumeric() || *b == b'-')
        },
        _ => false,
    }
}

#[must_use]
pub fn plain_address(text: &str) -> bool {
    let Some((local, domain)) = text.split_once('@') else {
        return false;
    };
    let labels: Vec<&str> = domain.split('.').collect();
    !local.is_empty()
        && local.chars().all(local_char)
        && labels.len() >= 2
        && labels.iter().all(|l| label(l))
}

fn encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        let kept = byte.is_ascii_alphanumeric()
            || matches!(
                byte,
                b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')'
            );
        if kept {
            out.push(char::from(byte));
        } else {
            out.push('%');
            out.push(char::from(HEX[usize::from(byte >> 4)]));
            out.push(char::from(HEX[usize::from(byte & 0x0f)]));
        }
    }
    out
}

fn crlf(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\n', "\r\n")
}

#[must_use]
pub fn mailto(to: &str, subject: &str, body: &str) -> Option<String> {
    if !plain_address(to) {
        return None;
    }
    if subject.encode_utf16().count() > LONGEST_SUBJECT
        || body.encode_utf16().count() > LONGEST_BODY
    {
        return None;
    }
    Some(format!(
        "mailto:{to}?subject={}&body={}",
        encode(subject),
        encode(&crlf(body))
    ))
}

/// The message that carries an invitation's link, in the app's language,
/// as a `mailto:`; none when the address is not one plain email.
#[must_use]
pub fn invite_mail(locale: Locale, document: &str, made: &MadeInvite) -> Option<String> {
    let subject = W::InviteSubject.say(locale, &[("name", document)]);
    let body = W::InviteBody.say(locale, &[("name", document), ("url", made.url.as_str())]);
    mailto(&made.email, &subject, &body)
}
