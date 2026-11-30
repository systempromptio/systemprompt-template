//! Glyphs the kit's set lacks, drawn on its 16 pt grid with a 1 pt stroke in
//! `currentColor`, so they sit beside `rune_kit::glyphs` and take the same
//! icon colours. Each is named for the thing it draws, not for a screen.

use crate::theme::rune::Icon;

// Why: an inbox is a tray, a box open at the top with the notch a message
// drops into; the kit has only a document page.
pub static INBOX: Icon = Icon {
    name: "sp-inbox",
    view: 16.0,
    body: r#"<path d="M1.5 9H5L6 10.75H10L11 9H14.5M1.5 9V13.5H14.5V9M1.5 9L3.5 2.5H12.5L14.5 9" stroke="currentColor" stroke-linejoin="round" fill="none"/>"#,
};

// Why: settings is the cog, eight teeth around a hub; the kit has none.
pub static GEAR: Icon = Icon {
    name: "sp-gear",
    view: 16.0,
    body: r#"<path d="M12.92 7.12L14.45 7.24L14.45 8.76L12.92 8.88L12.1 10.86L13.1 12.02L12.02 13.1L10.86 12.1L8.88 12.92L8.76 14.45L7.24 14.45L7.12 12.92L5.14 12.1L3.98 13.1L2.9 12.02L3.9 10.86L3.08 8.88L1.55 8.76L1.55 7.24L3.08 7.12L3.9 5.14L2.9 3.98L3.98 2.9L5.14 3.9L7.12 3.08L7.24 1.55L8.76 1.55L8.88 3.08L10.86 3.9L12.02 2.9L13.1 3.98L12.1 5.14Z" stroke="currentColor" stroke-linejoin="round" fill="none"/><circle cx="8" cy="8" r="2" stroke="currentColor" fill="none"/>"#,
};

// Why: an approval is a shield with a tick, something reviewed and let
// through; a bare tick reads as done, not as approved.
pub static SHIELD_CHECK: Icon = Icon {
    name: "sp-shield-check",
    view: 16.0,
    body: r#"<path d="M8 1.5L13.5 3.5V7.5C13.5 10.8 11.2 13.3 8 14.5C4.8 13.3 2.5 10.8 2.5 7.5V3.5L8 1.5Z" stroke="currentColor" stroke-linejoin="round" fill="none"/><path d="M5.5 8L7.25 9.75L10.5 6.5" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

// Why: a pushed page leads with a chevron to the leading edge; the kit
// has only up and down.
pub static CHEVRON_LEFT: Icon = Icon {
    name: "sp-chevron-left",
    view: 16.0,
    body: r#"<path d="M9.5 5L6.5 8L9.5 11" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

// Why: a retry is the circular arrow, the same work started again; a plain
// arrow reads as going forward.
pub static REFRESH: Icon = Icon {
    name: "sp-refresh",
    view: 16.0,
    body: r#"<path d="M13.5 8A5.5 5.5 0 1 1 11.9 4.1" stroke="currentColor" stroke-linecap="round" fill="none"/><path d="M12 1.5V4.25H9.25" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};
