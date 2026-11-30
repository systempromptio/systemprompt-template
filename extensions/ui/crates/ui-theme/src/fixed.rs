//! The values the kit reads that the theme declaration has no field for yet.
//! Each is named here once and reaches the components as a `Tokens` field,
//! so a later schema field replaces the constant without touching a view.

// Why: the native bar's only motion (05-native-feel.md section 4), in
// seconds. The theme's springs of the same names set the web console's
// timings, which this must not change, so the native values live here.
pub(crate) const OVERLAY_IN: f32 = 0.10;
pub(crate) const OVERLAY_OUT: f32 = 0.08;
pub(crate) const DISCLOSURE: f32 = 0.12;
pub(crate) const REFLOW: f32 = 0.12;
pub(crate) const PANEL_DURATION: f32 = 0.15;
// Why: decision F-D25, the one switch for the notched corner on surfaces.
// Off, every card, dialog and control draws the small radius on all four
// corners (native bar N5) and only the brand mark is notched; on, they take
// the theme's notched shapes. The web console's corners are not affected.
pub(crate) const NOTCHED_SURFACES: bool = false;
// Why: a toast's time on screen in seconds: long enough to read a two-line
// toast and reach its undo.
pub(crate) const TOAST_TIMEOUT: f64 = 6.0;
// Why: the sidebar's open width in tall rows, the width the desktop frame
// was drawn at.
pub(crate) const SIDEBAR_WIDTH_IN_ROWS: f32 = 7.0;
// Why: a box's outline is half a rule's weight, one device pixel at 2x, so a
// box reads as outlined rather than framed.
pub(crate) const EDGE_OF_HAIRLINE: f32 = 0.5;
