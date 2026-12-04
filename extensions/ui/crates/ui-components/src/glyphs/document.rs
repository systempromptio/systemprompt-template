//! The document glyphs: details, present, list and grid views, sort, upload,
//! download and the file kinds.

use crate::theme::rune::Icon;

pub static DETAILS: Icon = Icon {
    name: "sp-details",
    view: 16.0,
    body: r#"<path d="M2.5 2.5H13.5V13.5H2.5Z" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M8 7.25V10.5" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M8 5.25V5.5" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub static PRESENT: Icon = Icon {
    name: "sp-present",
    view: 16.0,
    body: r#"<path d="M2 3H14V11H2Z" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M8 11V14M5.5 14H10.5" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M7 5.25V8.75L9.75 7Z" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub static VIEW_LIST: Icon = Icon {
    name: "sp-view-list",
    view: 16.0,
    body: r#"<path d="M2.5 3.5H13.5V6.5H2.5ZM2.5 9.5H13.5V12.5H2.5Z" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub static VIEW_GRID: Icon = Icon {
    name: "sp-view-grid",
    view: 16.0,
    body: r#"<path d="M2.5 2.5H7V7H2.5ZM9 2.5H13.5V7H9ZM2.5 9H7V13.5H2.5ZM9 9H13.5V13.5H9Z" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub static SORT: Icon = Icon {
    name: "sp-sort",
    view: 16.0,
    body: r#"<path d="M5 13V3M2.5 5.5L5 3L7.5 5.5" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M11 3V13M8.5 10.5L11 13L13.5 10.5" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub static UPLOAD: Icon = Icon {
    name: "sp-upload",
    view: 16.0,
    body: r#"<path d="M8 11V2.5M4.5 6L8 2.5L11.5 6" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M2.5 10.5V13.5H13.5V10.5" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub static HOME: Icon = Icon {
    name: "sp-home",
    view: 16.0,
    body: r#"<path d="M2 7.5L8 2.5L14 7.5" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M3.5 6.5V13.5H12.5V6.5" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M6.5 13.5V9.5H9.5V13.5" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub static OUTLINE: Icon = Icon {
    name: "sp-outline",
    view: 16.0,
    body: r#"<path d="M2.5 3H13.5M5 6.5H13.5M5 10H13.5M2.5 13.5H8.5" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub static SIDE_PANEL: Icon = Icon {
    name: "sp-side-panel",
    view: 16.0,
    body: r#"<path d="M2 3H14V13H2Z" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M10 3V13" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub static SHEET: Icon = Icon {
    name: "sp-sheet",
    view: 16.0,
    body: r#"<path d="M3.5 1.5H9.5L12.5 4.5V14.5H3.5Z" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M9.5 1.5V4.5H12.5" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M5.5 8H10.5M5.5 11H10.5M8 8V11" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub static DECK: Icon = Icon {
    name: "sp-deck",
    view: 16.0,
    body: r#"<path d="M3.5 1.5H9.5L12.5 4.5V14.5H3.5Z" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M9.5 1.5V4.5H12.5" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M5.5 8H10.5V11.5H5.5Z" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};


pub static PDF: Icon = Icon {
    name: "sp-pdf",
    view: 16.0,
    body: r#"<path d="M3.5 1.5H9.5L12.5 4.5V14.5H3.5Z" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M9.5 1.5V4.5H12.5" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M6 12.5V7.5H8.25C9.5 7.5 9.5 10 8.25 10H6" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub static DOWNLOAD: Icon = Icon {
    name: "sp-download",
    view: 16.0,
    body: r#"<path d="M8 2.5V11M4.5 7.5L8 11L11.5 7.5" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M2.5 10.5V13.5H13.5V10.5" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};
