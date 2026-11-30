//! The values the kit reads that the theme declaration has no field for yet.
//! Each is named here once and reaches the components as a `Tokens` field,
//! so a later schema field replaces the constant without touching a view.

// Why: a popup fades out in four fifths of its fade in (native bar section
// 4: 100 ms in, 80 ms out); the declaration names only the entrance.
pub(crate) const OVERLAY_OUT_OF_IN: f32 = 0.8;
// Why: the sidebar and details panel change width over 150 ms with no
// bounce (native bar section 4); the pinned schema has no panel spring.
pub(crate) const PANEL_DURATION: f32 = 0.15;
// Why: a toast's time on screen in seconds: long enough to read a two-line
// toast and reach its undo.
pub(crate) const TOAST_TIMEOUT: f64 = 6.0;
// Why: the sidebar's open width in tall rows, the width the desktop frame
// was drawn at.
pub(crate) const SIDEBAR_WIDTH_IN_ROWS: f32 = 7.0;
// Why: a box's outline is half a rule's weight, one device pixel at 2x, so a
// box reads as outlined rather than framed.
pub(crate) const EDGE_OF_HAIRLINE: f32 = 0.5;
