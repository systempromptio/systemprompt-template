//! The values the kit reads that the theme declaration has no field for yet.
//! Each is named here once and reaches the components as a `Tokens` field,
//! so a later schema field replaces the constant without touching a view.

// Why: the scale a held press shrinks a pressable to, Rune's documented
// press.
pub(crate) const PRESS_SCALE: f32 = 0.97;
// Why: the scale an overlay with no measured width enters from, the value
// Rune's kit uses for its own overlays.
pub(crate) const OVERLAY_SCALE: f32 = 0.96;
// Why: how far an overlay's edge travels on entry, in steps of the space
// scale's smallest step; two keep a reversal under the motion audit's point
// a frame.
pub(crate) const OVERLAY_TRAVEL_IN_XXS: f32 = 2.0;
// Why: a toast's time on screen in seconds: long enough to read a two-line
// toast and reach its undo.
pub(crate) const TOAST_TIMEOUT: f64 = 6.0;
// Why: the sidebar's open width in tall rows, the width the desktop frame
// was drawn at.
pub(crate) const SIDEBAR_WIDTH_IN_ROWS: f32 = 7.0;
// Why: a box's outline is half a rule's weight, one device pixel at 2x, so a
// box reads as outlined rather than framed.
pub(crate) const EDGE_OF_HAIRLINE: f32 = 0.5;
