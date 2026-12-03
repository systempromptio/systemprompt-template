//! The phone's colour roles: the names a touch screen's views draw with,
//! each a projection of a shared role, the same kit palette every host
//! reads, so a brand or a colour theme restyles the phone and the desktop
//! with one declaration. Two things no role carries are the brand's extras,
//! declared per scheme and shared by every host: the `avatar-tint-N` tints
//! and `surface-grouped`, the ground a grouped page's cards sit on.

use rune::Color;
use rune_kit::Palette;

use crate::reader::{AVATAR_TINT, GROUPED_GROUND, Reader};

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

// Why: rune-kit's palette is the shared roles as every host draws them, the
// system accent already followed (`accent::follow`), so the phone's fill,
// ring and unread mark move with the desktop's. The role each slot holds is
// set in `kit::palette`: page is surface.app, bg_deep surface.sunken,
// layer_01 surface.raised, layer_02 surface.hover (the desktop's own user
// message), layer_04 surface.selected, border_base border.divider,
// border_muted border.subtle, text_weak text.muted, border_active
// accent.base, bg_accent accent.fill, surface_disabled interaction.disabled.
pub(crate) fn phone_colors(r: &Reader<'_>, c: &Palette) -> PhoneColors {
    PhoneColors {
        canvas: c.page,
        grouped_canvas: r.ground(GROUPED_GROUND),
        grouped_card: c.layer_01,
        raised: c.layer_01,
        sheet: c.layer_01,
        hairline: c.border_base,
        row_divider: c.border_muted,
        user_bubble: c.layer_02,
        code_band: c.bg_deep,
        inline_code: c.bg_deep,
        selected_row: c.layer_04,
        pressed: c.pressed,
        text_strong: c.text_base,
        text: c.text_base,
        text_body: c.text_base,
        text_secondary: c.text_muted,
        text_tertiary: c.text_weak,
        signal: c.border_active,
        focus_ring: c.border_focus,
        send_fill: c.bg_accent,
        send_fg: c.text_contrast,
        send_idle: c.surface_disabled,
        scrim: c.scrim,
        avatars: std::array::from_fn(|i| r.extra(&format!("{AVATAR_TINT}{i}"))),
    }
}
