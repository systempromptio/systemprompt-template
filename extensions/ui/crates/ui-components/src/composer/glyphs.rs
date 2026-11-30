//! The composer's send and stop marks, on the kit's 16 pt grid in
//! `currentColor`.

use crate::theme::rune::Icon;

// Why: Send: an arrow up, the message going out.
pub static ARROW_UP: Icon = Icon {
    name: "sp-arrow-up",
    view: 16.0,
    body: r#"<path d="M8 13V3.25M3.75 7.5L8 3.25L12.25 7.5" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

// Why: Stop: a filled rounded square, the reply halted.
pub static STOP: Icon = Icon {
    name: "sp-stop",
    view: 16.0,
    body: r#"<rect x="4.5" y="4.5" width="7" height="7" rx="1.5" fill="currentColor"/>"#,
};
