//! The glyphs a command leads with in an action sheet: what the command
//! does to the thing it was opened on.

use crate::theme::rune::Icon;

pub static PENCIL: Icon = Icon {
    name: "sp-pencil",
    view: 16.0,
    body: r#"<path d="M11 2.5L13.5 5L5.5 13H3V10.5L11 2.5Z" stroke="currentColor" stroke-linejoin="round" fill="none"/><path d="M9.5 4L12 6.5" stroke="currentColor" fill="none"/>"#,
};

pub static ARCHIVE: Icon = Icon {
    name: "sp-archive",
    view: 16.0,
    body: r#"<path d="M2 3H14V5.5H2V3Z" stroke="currentColor" stroke-linejoin="round" fill="none"/><path d="M3 5.5V13H13V5.5" stroke="currentColor" stroke-linejoin="round" fill="none"/><path d="M6.5 8.5H9.5" stroke="currentColor" stroke-linecap="round" fill="none"/>"#,
};

pub static TRASH: Icon = Icon {
    name: "sp-trash",
    view: 16.0,
    body: r#"<path d="M2.5 4.5H13.5M6 4.5V2.5H10V4.5" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M4 4.5L4.75 13.5H11.25L12 4.5" stroke="currentColor" stroke-linejoin="round" fill="none"/>"#,
};

pub static PAUSE: Icon = Icon {
    name: "sp-pause",
    view: 16.0,
    body: r#"<path d="M5.5 3V13M10.5 3V13" stroke="currentColor" stroke-linecap="round" fill="none"/>"#,
};

pub static SHARE: Icon = Icon {
    name: "sp-share",
    view: 16.0,
    body: r#"<path d="M8 10V2M5 4.75L8 2L11 4.75" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M3 8.5V13.5H13V8.5" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};
