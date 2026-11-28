//! The built-in palettes: systemprompt, the site's warm neutrals with its red
//! accent, and graphite, a neutral grey with a blue accent.

mod graphite;
mod systemprompt;

pub(super) use graphite::{GRAPHITE_DARK, GRAPHITE_LIGHT};
pub(super) use systemprompt::{SYSTEMPROMPT_DARK, SYSTEMPROMPT_LIGHT};

use super::color::Color;

const fn c(red: u8, green: u8, blue: u8) -> Color {
    Color::hex(u32::from_be_bytes([0, red, green, blue]))
}
