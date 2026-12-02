//! The phone's colour roles: the surfaces, text tiers and marks a touch
//! screen draws with, read from the brand's `phone-*` extras. They are
//! declared per scheme in `themes/<brand>/theme.json`, so a fork restyles
//! the phone with data alone, as it does the kit.

use rune::Color;

use crate::reader::Reader;

pub const AVATAR_TINTS: usize = 8;

/// The phone's surfaces, from back to front, and the colours drawn on them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PhoneColors {
    pub canvas: Color,
    pub grouped_canvas: Color,
    pub grouped_card: Color,
    pub raised: Color,
    pub sheet: Color,
    pub hairline: Color,
    pub row_divider: Color,
    pub user_bubble: Color,
    pub code_band: Color,
    pub inline_code: Color,
    pub selected_row: Color,
    pub pressed: Color,
    pub text_strong: Color,
    pub text: Color,
    pub text_body: Color,
    pub text_secondary: Color,
    pub text_tertiary: Color,
    pub signal: Color,
    pub focus_ring: Color,
    pub send_fill: Color,
    pub send_fg: Color,
    pub send_idle: Color,
    pub scrim: Color,
    pub avatars: [Color; AVATAR_TINTS],
}

impl PhoneColors {
    #[must_use]
    pub fn avatar(&self, id: &str) -> Color {
        let hash = id.bytes().fold(0x811c_9dc5u32, |acc, byte| {
            (acc ^ u32::from(byte)).wrapping_mul(0x0100_0193)
        });
        self.avatars[hash as usize % AVATAR_TINTS]
    }
}

pub(crate) fn phone_colors(r: &Reader<'_>) -> PhoneColors {
    let x = |name: &str| r.extra(&format!("phone-{name}"));
    PhoneColors {
        canvas: x("canvas"),
        grouped_canvas: x("grouped-canvas"),
        grouped_card: x("grouped-card"),
        raised: x("raised"),
        sheet: x("sheet"),
        hairline: x("hairline"),
        row_divider: x("row-divider"),
        user_bubble: x("user-bubble"),
        code_band: x("code-band"),
        inline_code: x("inline-code"),
        selected_row: x("selected-row"),
        pressed: x("pressed"),
        text_strong: x("text-strong"),
        text: x("text"),
        text_body: x("text-body"),
        text_secondary: x("text-secondary"),
        text_tertiary: x("text-tertiary"),
        signal: x("signal"),
        focus_ring: x("focus-ring"),
        send_fill: x("send-fill"),
        send_fg: x("send-fg"),
        send_idle: x("send-idle"),
        scrim: x("scrim"),
        avatars: std::array::from_fn(|i| x(&format!("avatar-{i}"))),
    }
}
