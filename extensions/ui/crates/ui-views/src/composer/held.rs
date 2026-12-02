//! What the composer says about each file beside its name: its kind and
//! size once read, and a file it could not take with the one-line reason,
//! which stays on the draft until removed and is never sent.

/// What kind of file an attachment is, as the engine reads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttachmentKind {
    Image,
    Pdf,
    Text,
}

/// What the host learned of an attached file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AttachmentDetail {
    pub kind: AttachmentKind,
    pub bytes: u64,
}

/// A file the composer could not take, and why, in one line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    pub name: String,
    pub cause: String,
}

const KB: u64 = 1024;
const MB: u64 = KB * 1024;

// Why: the chip's words: the kind and the size, short (`Image, 1.2 MB`).
#[must_use]
pub(crate) fn attachment_words(detail: AttachmentDetail) -> String {
    let kind = match detail.kind {
        AttachmentKind::Image => "Image",
        AttachmentKind::Pdf => "PDF",
        AttachmentKind::Text => "File",
    };
    format!("{kind}, {}", attachment_size(detail.bytes))
}

#[must_use]
pub fn attachment_size(bytes: u64) -> String {
    if bytes >= MB {
        let tenths = bytes * 10 / MB;
        format!("{}.{} MB", tenths / 10, tenths % 10)
    } else if bytes >= KB {
        format!("{} KB", bytes.div_ceil(KB))
    } else {
        format!("{bytes} bytes")
    }
}
