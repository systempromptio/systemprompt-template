//! Glyphs for the phone's rows and navigation that the kit's set lacks,
//! drawn on its 16 pt grid with a 1 pt stroke in `currentColor`, so they
//! take the row's ink like `rune_kit::glyphs`.

use crate::theme::rune::Icon;

pub static CHEVRON_RIGHT: Icon = Icon {
    name: "sp-chevron-right",
    view: 16.0,
    body: r#"<path d="M6.5 5L9.5 8L6.5 11" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub static COMPOSE: Icon = Icon {
    name: "sp-compose",
    view: 16.0,
    body: r#"<path d="M13.5 8.5V13.5H2.5V2.5H7.5" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M11.5 1.75L14.25 4.5L8.5 10.25H5.75V7.5L11.5 1.75Z" stroke="currentColor" stroke-linejoin="round" fill="none"/>"#,
};

// Why: Home: a house, a roof over a box.
pub static HOME: Icon = Icon {
    name: "sp-home",
    view: 16.0,
    body: r#"<path d="M1.75 7.25L8 2L14.25 7.25M3.5 6V14H12.5V6" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M6.5 14V10H9.5V14" stroke="currentColor" stroke-linejoin="round" fill="none"/>"#,
};

pub static PLAY: Icon = Icon {
    name: "sp-play",
    view: 16.0,
    body: r#"<path d="M4.5 2.75L13 8L4.5 13.25Z" stroke="currentColor" stroke-linejoin="round" fill="none"/>"#,
};
