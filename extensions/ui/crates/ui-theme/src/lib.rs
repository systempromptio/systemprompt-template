//! Theme layer for the native UI: a brand's declaration, resolved by core's
//! `systemprompt-theme`, turned into Rune's `Theme` and every `rune_kit::Kit`
//! field, plus the token groups the kit has no slot for (diff and syntax
//! colours, the chart series palette, the named springs, heading styles, the
//! space scale, icon sizes).
//!
//! The two brands under `extensions/ui/themes` are embedded at build time
//! ([`Embedded`]); a `theme.json` on disk loads at run time through the same
//! function ([`UiTheme::from_json`]), so a user's or an instance's theme needs
//! no rebuild. Nothing here names a colour, size or duration: every value is
//! read from the resolved theme through one reader, which also records what it
//! read, so a test can prove that no declared token goes unused (gate G8).
//!
//! The dependency chain is ui-theme -> ui-components -> ui-views -> hosts;
//! the toolkit crates are re-exported for the layers above.

mod accent;
mod chart;
mod colour;
mod colour_set;
mod error;
mod ext;
mod fixed;
mod fonts;
mod kit;
mod kit_groups;
mod kit_metrics;
mod kit_motion;
mod materials;
mod phone;
mod reader;
mod rune_doc;
mod strings;
mod text;
mod theme;

pub use error::ThemeError;
pub use accent::{InstallOptions, system_accent};
pub use chart::{CHART_SERIES, ChartColors};
pub use colour::{
    BRAND_COLOURS, ColourTheme, colour_theme, colour_themes, set_colour_theme, swatch,
};
pub use ext::{
    Materials,
    Effects,
    Density, DiffColors, ExtraColors, Headings, Icons, Layout, Motion, Rows, Shapes, Space,
    SyntaxColors, Tokens,
};
pub use fixed::INTERFACE_FAMILIES;
pub use fonts::Embedded;
pub use phone::{AVATAR_TINTS, PhoneColors};
pub use rune;
pub use rune_kit;
pub use systemprompt_theme as source;
pub use text::{TextPrefs, set_text, text};
pub use theme::{Coverage, MONO_SLOT, UiTheme, current, install, install_with};
