//! Who draws what stands around a section's page.

/// Who draws a page's title, its way back and its one create action: the
/// page itself, or a host whose own bar holds them and presents a row's menu
/// itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum PageChrome {
    #[default]
    InPage,
    Host,
}
