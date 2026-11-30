//! The phone's colour roles: the surfaces, text tiers and marks a touch
//! screen draws with, read from the brand's `phone-*` extras. They are
//! declared per scheme in `themes/<brand>/theme.json`, so a fork restyles
//! the phone with data alone, as it does the kit.

use rune::Color;

use crate::reader::Reader;

/// How many avatar tints a brand declares (`phone-avatar-0` onwards).
pub const AVATAR_TINTS: usize = 8;

/// The phone's surfaces, from back to front, and the colours drawn on them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PhoneColors {
    /// A plain page: the transcript, the drawer, sign-in.
    pub canvas: Color,
    /// The ground behind grouped cards: settings, approvals, inbox.
    pub grouped_canvas: Color,
    /// A card or row group on `grouped_canvas`.
    pub grouped_card: Color,
    /// Something lifted above the page: the composer, a popover.
    pub raised: Color,
    /// A bottom sheet.
    pub sheet: Color,
    /// The one-point outline of a raised surface.
    pub hairline: Color,
    /// The rule between rows inside a card.
    pub row_divider: Color,
    pub user_bubble: Color,
    /// The band behind a code block.
    pub code_band: Color,
    /// The fill behind inline code.
    pub inline_code: Color,
    /// The row that is the current page in a list.
    pub selected_row: Color,
    /// A row or control held under the finger.
    pub pressed: Color,
    /// Titles and emphasis.
    pub text_strong: Color,
    pub text: Color,
    /// Transcript prose, a step below `text`.
    pub text_body: Color,
    pub text_secondary: Color,
    pub text_tertiary: Color,
    /// Unread and new-item marks.
    pub signal: Color,
    pub focus_ring: Color,
    /// The send control while it can send, and what is drawn on it.
    pub send_fill: Color,
    pub send_fg: Color,
    /// The send control while the draft is empty.
    pub send_idle: Color,
    /// What dims the page under the drawer or a sheet, at full strength.
    pub scrim: Color,
    /// Tints for a person's, agent's or project's initial.
    pub avatars: [Color; AVATAR_TINTS],
}

impl PhoneColors {
    /// The tint for `id`: the same id always gets the same tint.
    #[must_use]
    pub fn avatar(&self, id: &str) -> Color {
        let hash = id.bytes().fold(0x811c_9dc5_u32, |acc, byte| {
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
