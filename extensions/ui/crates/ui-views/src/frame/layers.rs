//! The header's page layers: the tabs a page or the working pane puts in
//! the one header row, with the controls that lead and trail them. The
//! centre zone (over the conversation) carries the page's own layer, such as
//! Settings' sections; the trail zone (over the working pane) carries the
//! pane's layers (its destinations and Details) with Back, Forward and
//! Close. A tab press is [`FrameIntent::SelectLayer`](super::FrameIntent)
//! with the tab's key; the host that built the tabs resolves the key.

use systemprompt_ui_components::theme::rune::{El, Icon};

/// One tab of a header layer. `key` is what the press hands back; `badge`
/// is a count drawn on the tab (the inbox's unread), left out at `None`.
#[derive(Debug, Clone)]
pub struct LayerTab {
    pub key: String,
    pub label: String,
    pub glyph: Option<&'static Icon>,
    pub selected: bool,
    pub badge: Option<usize>,
}

impl LayerTab {
    #[must_use]
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            glyph: None,
            selected: false,
            badge: None,
        }
    }

    #[must_use]
    pub const fn glyph(mut self, glyph: &'static Icon) -> Self {
        self.glyph = Some(glyph);
        self
    }

    #[must_use]
    pub const fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    #[must_use]
    pub const fn badge(mut self, badge: Option<usize>) -> Self {
        self.badge = badge;
        self
    }
}

/// A zone's layer: `lead` controls, then the tabs, then `trail` controls,
/// in reading order. The lead and trail controls are built by their owner
/// with their own presses; the header only places them.
#[derive(Default)]
pub struct HeaderLayers {
    pub tabs: Vec<LayerTab>,
    pub lead: Vec<El>,
    pub trail: Vec<El>,
}

/// The key prefix of a Settings section tab (`settings.<section id>`).
pub const SETTINGS_LAYER: &str = "settings.";
/// The key prefix of a working pane tab (`pane.<destination id>`, and
/// [`PANE_DETAILS`]).
pub const PANE_LAYER: &str = "pane.";
pub const PANE_DETAILS: &str = "pane.details";
