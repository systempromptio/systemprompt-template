//! How the person sets the window's content out: where the session tabs
//! sit, how wide the conversation's column runs, and which parts of a
//! message show. The host holds a [`LayoutPrefs`] and hands it to the frame
//! in [`FrameParts::layout`](super::FrameParts::layout).

// Why: the conversation column's widest line at each width: a focused
// measure for prose, a comfortable one for prose with code, and a wide one
// for diffs and tables. Points, whatever the brand's row height.
pub const FOCUSED_COLUMN: f32 = 680.0;
pub const COMFORTABLE_COLUMN: f32 = 800.0;
pub const WIDE_COLUMN: f32 = 1040.0;

/// Where the open sessions' tabs sit.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum TabLayout {
    #[default]
    TopTabs,
    SideTabs,
}

/// How wide the conversation's centred column runs at Regular and Wide.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum TimelineWidth {
    Focused,
    #[default]
    Comfortable,
    Wide,
}

impl TimelineWidth {
    #[must_use]
    pub const fn column(self) -> f32 {
        match self {
            Self::Focused => FOCUSED_COLUMN,
            Self::Comfortable => COMFORTABLE_COLUMN,
            Self::Wide => WIDE_COLUMN,
        }
    }
}

/// The person's layout preferences, each independent of the others.
/// `side_open` is whether the side tab strip is open or folded to its
/// icon rail.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct LayoutPrefs {
    pub tabs: TabLayout,
    pub timeline: TimelineWidth,
    pub collapse_long_messages: bool,
    pub wrap_code: bool,
    pub show_agent: bool,
    pub side_open: bool,
}

impl Default for LayoutPrefs {
    fn default() -> Self {
        Self {
            tabs: TabLayout::default(),
            timeline: TimelineWidth::default(),
            collapse_long_messages: true,
            wrap_code: true,
            show_agent: true,
            side_open: true,
        }
    }
}
