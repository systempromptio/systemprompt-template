//! The values the kit reads that the theme declaration has no field for yet.
//! Each is named here once and reaches the components as a `Tokens` field,
//! so a later schema field replaces the constant without touching a view.

// Why: the native bar's motion (05-native-feel.md section 4) is Fluent's:
// the WinUI durations, in seconds. The theme's springs set the web
// console's timings, which this must not change, so the native values live
// here.
pub(crate) const FAST: f32 = 0.083;
pub(crate) const NORMAL: f32 = 0.167;
pub(crate) const SLOW: f32 = 0.25;
pub(crate) const EMPHASIS: f32 = 0.333;
// Why: a flyout enters on `normal` and leaves on `fast`; a disclosure, a
// tab's width and a panel move on the critically damped layout spring.
pub(crate) const OVERLAY_IN: f32 = NORMAL;
pub(crate) const OVERLAY_OUT: f32 = FAST;
pub(crate) const LAYOUT: f32 = SLOW;
// Why: Fluent's decelerate (entering) and accelerate (leaving) curves, as
// cubic Bezier control points.
pub(crate) const DECELERATE: [f32; 4] = [0.1, 0.9, 0.2, 1.0];
pub(crate) const ACCELERATE: [f32; 4] = [0.7, 0.0, 1.0, 0.5];
// Why: a list's first showing staggers at most this many rows this far
// apart; the rest land with the last.
pub(crate) const STAGGER_STEP: f32 = 0.020;
pub(crate) const STAGGER_MAX: usize = 8;
// Why: how far a flyout rises and a new message rises as it fades in, and
// the scale a dialog grows from, in points and as a factor.
pub(crate) const FLYOUT_RISE: f32 = 8.0;
pub(crate) const MESSAGE_RISE: f32 = 4.0;
pub(crate) const DIALOG_FROM: f32 = 0.98;
// Why: the phone's finger-driven motion (05-native-feel.md section 7.1), in
// seconds, none with bounce. UIKit's navigation push lasts about 0.35 s; the
// drawer is a panel spring sized for its longer travel; a sheet takes the
// system's presentation time; the keyboard's default is UIKit's usual 0.25 s
// until the host reports the keyboard's own duration.
pub(crate) const NAV: f32 = 0.35;
pub(crate) const DRAWER: f32 = 0.28;
pub(crate) const SHEET: f32 = 0.40;
pub(crate) const KEYBOARD: f32 = 0.25;
// Why: a released drag settles where it would be this many seconds later at
// the finger's last speed, so a flick decides the side as well as the
// position does (UIKit's interactive pop projects the same way).
pub(crate) const RELEASE_LOOKAHEAD: f32 = 0.15;
// Why: the page a pushed page or the drawer covers slides this share of the
// covering travel toward the leading edge, as UIKit's push does.
pub(crate) const DRIFT: f32 = 0.3;
// Why: OpenCode's scrim falloff: the dim is the scrim's alpha times the
// progress raised to this power, so it stays light early in a drag.
pub(crate) const DIM_FALLOFF: f32 = 1.3;
// Why: Fluent's materials (native bar N5). Over Mica Alt the conversation is
// one layer whose fill the material tints faintly, and a transient surface's
// fill is a tint over the blur behind it: enough of the fill stays that text
// keeps its contrast. Dark surfaces let less through, as Windows' own do.
pub(crate) const MATERIAL_SURFACE_LIGHT: f32 = 0.70;
pub(crate) const MATERIAL_SURFACE_DARK: f32 = 0.55;
// Why: a transient surface keeps this much of its fill over the blur, and
// blurs what lies behind by this sigma in points: enough that no text behind
// a flyout or a dialog stays legible (NF Acrylic), in either scheme.
pub(crate) const MATERIAL_OVERLAY_LIGHT: f32 = 0.92;
pub(crate) const MATERIAL_OVERLAY_DARK: f32 = 0.90;
pub(crate) const MATERIAL_BLUR: f32 = 30.0;
// Why: the signature moments' strengths per scheme (native bar section
// 4.2). The sheen adds light, so over a dark ground it is kept far lower or
// it reads as a block; the wash is a whisper of colour, dimmer in dark,
// where an accent wash reads as fire; the arrival glow is a tight edge.
pub(crate) const SHEEN_LIGHT: f32 = 0.30;
pub(crate) const SHEEN_DARK: f32 = 0.08;
pub(crate) const SHEEN_PERIOD: f32 = 1.6;
pub(crate) const SHEEN_BAND: f32 = 20.0;
pub(crate) const WASH_LIGHT: f32 = 0.07;
pub(crate) const WASH_DARK: f32 = 0.035;
pub(crate) const GLOW_LIGHT: f32 = 0.5;
pub(crate) const GLOW_DARK: f32 = 0.4;
pub(crate) const GLOW_REACH: f32 = 5.0;
// Why: Fluent's overlay radius (flyouts, dialogs, the picker), in points;
// controls keep `CONTROL_RADIUS`.
pub(crate) const OVERLAY_RADIUS: f32 = 8.0;
// Why: Fluent's card radius, in points: a surface that holds content (the
// composer, a message, a card) rounds at 8 where a control rounds at 4, so
// the two read as different things at a glance.
pub(crate) const SURFACE_RADIUS: f32 = 8.0;
// Why: the glow behind the wordmark, the accent's opacity at its centre. It
// is tight and this strong on purpose: the CPU renderer draws a gradient in
// 8-bit steps with no dither, and a weak glow over a wide radius shows each
// step as a ring; a steep one keeps every step a few points wide.
pub(crate) const HALO_LIGHT: f32 = 0.13;
pub(crate) const HALO_DARK: f32 = 0.14;
// Why: Rune measures a virtual list only on a growth stack, but the native
// bar wants rows to land at once, so the growth spring is shorter than one
// frame and a height change has landed by the next frame.
pub(crate) const LANDING: f32 = 0.001;
// Why: decision F-D25, the one switch for the notched corner on surfaces.
// Off, every card, dialog and control draws the small radius on all four
// corners (native bar N5) and only the brand mark is notched; on, they take
// the theme's notched shapes. The web console's corners are not affected.
pub(crate) const NOTCHED_SURFACES: bool = false;
// Why: the one corner radius every native control and row draws with
// (button, icon button, chip, text field, select, list row), Fluent's 4,
// native bar N5, in points. The theme's `radius.sm` sets the web console's
// controls and stays as it is there.
pub(crate) const CONTROL_RADIUS: f32 = 4.0;
// Why: a desktop (Regular and Wide) row, bar and control is a tool's height,
// 28 to 32 points (native bar N9); the theme's row is clamped into it.
pub(crate) const DESKTOP_ROW_MIN: f32 = 28.0;
pub(crate) const DESKTOP_ROW_MAX: f32 = 32.0;
// Why: a finger on a compact width needs 44 points whatever density the
// brand declares for a pointer (Graphite declares 24).
pub(crate) const TOUCH_MIN: f32 = 44.0;
// Why: a toast's time on screen in seconds: long enough to read a two-line
// toast and reach its undo.
pub(crate) const TOAST_TIMEOUT: f64 = 6.0;
// Why: the sidebar's open width in tall rows, the width the desktop frame
// was drawn at.
pub(crate) const SIDEBAR_WIDTH_IN_ROWS: f32 = 7.0;
// Why: a box's outline is half a rule's weight, one device pixel at 2x, so a
// box reads as outlined rather than framed.
pub(crate) const EDGE_OF_HAIRLINE: f32 = 0.5;
// Why: the reader's size step (Settings, Text size) moves every type role by
// this factor per step, about a point at the body sizes, so the ramp keeps
// its proportions; one step down and three up keep the layout's rows whole.
pub(crate) const TEXT_STEP_RATIO: f32 = 1.0625;
pub(crate) const TEXT_STEP_MIN: i8 = -1;
pub(crate) const TEXT_STEP_MAX: i8 = 3;
// Why: decision 18, interface text draws in each platform's own face and the
// brand face is kept for the wordmark beside the brand mark. Rune queries only
// named families (a generic such as `system-ui` or `sans-serif` is dropped
// from the list), so each platform names its face as Rune finds it: Windows by
// its family names (the Variable face where Windows 11 ships it, Segoe UI
// before it), Apple platforms as "System Font", which Rune maps to the San
// Francisco files, and Android as Roboto. Linux has no one system face Rune can
// ask for, so the desktops' defaults are named in turn: GNOME's (Adwaita Sans,
// then Cantarell before GNOME 48), Ubuntu's, KDE's and Fedora's (Noto Sans),
// and DejaVu Sans, which every distribution carries. The web console's
// families come from the theme declaration and are not affected.
#[cfg(windows)]
pub const INTERFACE_FAMILIES: &[&str] =
    &["Segoe UI Variable Text", "Segoe UI Variable", "Segoe UI"];
#[cfg(target_vendor = "apple")]
pub const INTERFACE_FAMILIES: &[&str] = &["System Font"];
#[cfg(target_os = "android")]
pub const INTERFACE_FAMILIES: &[&str] = &["Roboto"];
#[cfg(not(any(windows, target_vendor = "apple", target_os = "android")))]
pub const INTERFACE_FAMILIES: &[&str] = &[
    "Adwaita Sans",
    "Cantarell",
    "Ubuntu Sans",
    "Ubuntu",
    "Noto Sans",
    "DejaVu Sans",
];
