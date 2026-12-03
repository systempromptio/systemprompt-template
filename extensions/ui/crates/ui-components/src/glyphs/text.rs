//! The text-editing glyphs: type styles, lists, indents, inserts, history and
//! links.

use crate::theme::rune::Icon;

pub static BOLD: Icon = Icon {
    name: "sp-bold",
    view: 16.0,
    body: r#"<path d="M4.5 2.5H8.5a2.75 2.75 0 0 1 0 5.5H4.5ZM4.5 8H9.5a2.75 2.75 0 0 1 0 5.5H4.5Z" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub static ITALIC: Icon = Icon {
    name: "sp-italic",
    view: 16.0,
    body: r#"<path d="M6.5 2.5H11.5M4.5 13.5H9.5M9.5 2.5L6.5 13.5" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub static UNDERLINE: Icon = Icon {
    name: "sp-underline",
    view: 16.0,
    body: r#"<path d="M4.5 2.5V7A3.5 3.5 0 0 0 11.5 7V2.5M3 14H13" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub static STRIKE: Icon = Icon {
    name: "sp-strike",
    view: 16.0,
    body: r#"<path d="M2.5 8H13.5" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M10.5 4.5C10 3.3 9 2.5 7.9 2.5C6.3 2.5 5.3 3.4 5.3 4.6C5.3 5.6 5.9 6.2 7 6.5" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M10.7 9.6C11 11.8 9.7 13.5 7.6 13.5C6.4 13.5 5.3 12.9 4.8 11.7" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub static LIST_BULLETS: Icon = Icon {
    name: "sp-list-bullets",
    view: 16.0,
    body: r#"<path d="M6 4H14M6 8H14M6 12H14M2.5 4V4.01M2.5 8V8.01M2.5 12V12.01" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub static LIST_NUMBERS: Icon = Icon {
    name: "sp-list-numbers",
    view: 16.0,
    body: r#"<path d="M7 4H14M7 8H14M7 12H14M2.5 3L3.5 2.5V6M2.5 10.2C3.1 9.4 4.5 9.7 4.5 10.6C4.5 11.4 2.5 12.2 2.5 13H4.5" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub static OUTDENT: Icon = Icon {
    name: "sp-outdent",
    view: 16.0,
    body: r#"<path d="M3 3H13M8 7H13M8 10H13M3 13H13M5.5 6.5L3 8.5L5.5 10.5" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub static INDENT: Icon = Icon {
    name: "sp-indent",
    view: 16.0,
    body: r#"<path d="M3 3H13M8 7H13M8 10H13M3 13H13M3 6.5L5.5 8.5L3 10.5" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub static DIVIDER: Icon = Icon {
    name: "sp-divider",
    view: 16.0,
    body: r#"<path d="M2 8H14" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub static PAGE_BREAK: Icon = Icon {
    name: "sp-page-break",
    view: 16.0,
    body: r#"<path d="M3 2V5H13V2M3 14V11H13V14M2 8H4M6 8H10M12 8H14" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub static TABLE: Icon = Icon {
    name: "sp-table",
    view: 16.0,
    body: r#"<path d="M2.5 3H13.5V13H2.5ZM2.5 6.5H13.5M2.5 10H13.5M8 3V13" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub static CLEAR_FORMAT: Icon = Icon {
    name: "sp-clear-format",
    view: 16.0,
    body: r#"<path d="M4 3H13M8.5 3L6.5 13M3 13H9M11 10L14 13M14 10L11 13" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub static REDO: Icon = Icon {
    name: "sp-redo",
    view: 16.0,
    body: r#"<path d="M10 3L13 6L10 9M13 6H6.5A3.5 3.5 0 0 0 6.5 13H10" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub static TEXT_STYLE: Icon = Icon {
    name: "sp-text-style",
    view: 16.0,
    body: r#"<path d="M2 13L6 3L10 13M3.6 9.5H8.4M11 6.5H14.5M12.75 6.5V13.5" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

// Why: undo is the arrow bending back to the leading edge, REDO mirrored.
pub static UNDO: Icon = Icon {
    name: "sp-undo",
    view: 16.0,
    body: r#"<path d="M5.5 3.5L2.5 6.5L5.5 9.5" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M2.5 6.5H10A3.5 3.5 0 0 1 10 13.5H7" stroke="currentColor" stroke-linecap="round" fill="none"/>"#,
};

// Why: a link is two chain links crossed by the line that joins them.
pub static LINK: Icon = Icon {
    name: "sp-link",
    view: 16.0,
    body: r#"<path d="M7 9.5L9.5 7" stroke="currentColor" stroke-linecap="round" fill="none"/><path d="M8.5 4.5L9.75 3.25A2.47 2.47 0 0 1 13.25 6.75L11.5 8.5" stroke="currentColor" stroke-linecap="round" fill="none"/><path d="M7.5 11.5L6.25 12.75A2.47 2.47 0 0 1 2.75 9.25L4.5 7.5" stroke="currentColor" stroke-linecap="round" fill="none"/>"#,
};

// Why: inline code is the pair of angle brackets.
pub static CODE: Icon = Icon {
    name: "sp-code",
    view: 16.0,
    body: r#"<path d="M5.5 4.5L2 8L5.5 11.5M10.5 4.5L14 8L10.5 11.5" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

// Why: a comment is the speech balloon with its tail at the lower left.
pub static COMMENT: Icon = Icon {
    name: "sp-comment",
    view: 16.0,
    body: r#"<path d="M2.5 3.5H13.5V10.5H7L4 13V10.5H2.5V3.5Z" stroke="currentColor" stroke-linejoin="round" fill="none"/>"#,
};
