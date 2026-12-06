//! The few-valued choices of the routine's options: whether it asks first,
//! when it notifies, the cloud's size, and where a folder choice stands.

/// Whether a task asks before it uses a tool.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Permission {
    #[default]
    Ask,
    Bypass,
}

/// When a task tells the person about a run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Notify {
    Every,
    #[default]
    Failures,
    Never,
}

/// The size a cloud task runs at.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum CloudSize {
    #[default]
    Standard,
    Large,
}

/// Where a folder choice stands: none asked, asked of the host, or the
/// host's dialog open.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum FolderAsk {
    #[default]
    Idle,
    Wanted,
    Open,
}
