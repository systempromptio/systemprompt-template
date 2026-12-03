//! The general-purpose glyphs: navigation, status, devices and the shell's own
//! marks.

use crate::theme::rune::Icon;

// Why: an inbox is a tray, a box open at the top with the notch a message
// drops into; the kit has only a document page.
pub static INBOX: Icon = Icon {
    name: "sp-inbox",
    view: 16.0,
    body: r#"<path d="M1.5 9H5L6 10.75H10L11 9H14.5M1.5 9V13.5H14.5V9M1.5 9L3.5 2.5H12.5L14.5 9" stroke="currentColor" stroke-linejoin="round" fill="none"/>"#,
};

// Why: settings is the cog, eight teeth around a hub; the kit has none.
pub static GEAR: Icon = Icon {
    name: "sp-gear",
    view: 16.0,
    body: r#"<path d="M12.92 7.12L14.45 7.24L14.45 8.76L12.92 8.88L12.1 10.86L13.1 12.02L12.02 13.1L10.86 12.1L8.88 12.92L8.76 14.45L7.24 14.45L7.12 12.92L5.14 12.1L3.98 13.1L2.9 12.02L3.9 10.86L3.08 8.88L1.55 8.76L1.55 7.24L3.08 7.12L3.9 5.14L2.9 3.98L3.98 2.9L5.14 3.9L7.12 3.08L7.24 1.55L8.76 1.55L8.88 3.08L10.86 3.9L12.02 2.9L13.1 3.98L12.1 5.14Z" stroke="currentColor" stroke-linejoin="round" fill="none"/><circle cx="8" cy="8" r="2" stroke="currentColor" fill="none"/>"#,
};

// Why: an approval is a shield with a tick, something reviewed and let
// through; a bare tick reads as done, not as approved.
pub static SHIELD_CHECK: Icon = Icon {
    name: "sp-shield-check",
    view: 16.0,
    body: r#"<path d="M8 1.5L13.5 3.5V7.5C13.5 10.8 11.2 13.3 8 14.5C4.8 13.3 2.5 10.8 2.5 7.5V3.5L8 1.5Z" stroke="currentColor" stroke-linejoin="round" fill="none"/><path d="M5.5 8L7.25 9.75L10.5 6.5" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

// Why: a pushed page leads with a chevron to the leading edge; the kit
// has only up and down.
pub static CHEVRON_LEFT: Icon = Icon {
    name: "sp-chevron-left",
    view: 16.0,
    body: r#"<path d="M9.5 5L6.5 8L9.5 11" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

// Why: a retry is the circular arrow, the same work started again; a plain
// arrow reads as going forward.
pub static REFRESH: Icon = Icon {
    name: "sp-refresh",
    view: 16.0,
    body: r#"<path d="M13.5 8A5.5 5.5 0 1 1 11.9 4.1" stroke="currentColor" stroke-linecap="round" fill="none"/><path d="M12 1.5V4.25H9.25" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

// Why: a request that needs the person is the warning triangle with its
// mark, the one sign of "look before you answer"; the kit has none.
pub static TRIANGLE_ALERT: Icon = Icon {
    name: "sp-triangle-alert",
    view: 16.0,
    body: r#"<path d="M8 2L14.5 13.5H1.5L8 2Z" stroke="currentColor" stroke-linejoin="round" fill="none"/><path d="M8 6.5V9.5" stroke="currentColor" stroke-linecap="round" fill="none"/><path d="M8 11.5V11.75" stroke="currentColor" stroke-linecap="round" fill="none"/>"#,
};
// Why: Send is an arrow up, the draft going up into the conversation; the
// kit's only arrow points right, which reads as next.
pub static ARROW_UP: Icon = Icon {
    name: "sp-arrow-up",
    view: 16.0,
    body: r#"<path d="M8 13V3M3.75 7.25L8 3L12.25 7.25" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

// Why: a git branch is two commits on a line with a third forking off it;
// the kit has no version-control mark.
pub static GIT_BRANCH: Icon = Icon {
    name: "sp-git-branch",
    view: 16.0,
    body: r#"<circle cx="4.5" cy="3.5" r="1.5" stroke="currentColor" fill="none"/><circle cx="4.5" cy="12.5" r="1.5" stroke="currentColor" fill="none"/><circle cx="11.5" cy="5" r="1.5" stroke="currentColor" fill="none"/><path d="M4.5 5V11M11.5 6.5C11.5 9 9 9.5 4.5 11" stroke="currentColor" stroke-linecap="round" fill="none"/>"#,
};

// Why: a folder that is not a repository is this machine's plain files, a
// monitor on its stand; a branch with a cross would read as an error.
pub static MONITOR: Icon = Icon {
    name: "sp-monitor",
    view: 16.0,
    body: r#"<rect x="1.5" y="2.5" width="13" height="8.5" rx="1" stroke="currentColor" fill="none"/><path d="M8 11V13.5M5.5 13.5H10.5" stroke="currentColor" stroke-linecap="round" fill="none"/>"#,
};

// Why: an agent is a small robot head with an antenna, a worker rather
// than a person; the kit's sparkle already stands for the model.
pub static AGENT: Icon = Icon {
    name: "sp-agent",
    view: 16.0,
    body: r#"<rect x="2.5" y="5" width="11" height="8.5" rx="2" stroke="currentColor" fill="none"/><path d="M8 5V2.5" stroke="currentColor" stroke-linecap="round" fill="none"/><circle cx="6" cy="9.25" r="0.75" fill="currentColor"/><circle cx="10" cy="9.25" r="0.75" fill="currentColor"/>"#,
};

// Why: home is the overview of everything open, four tiles in a grid; a
// house reads as a website's start page.
pub static GRID: Icon = Icon {
    name: "sp-grid",
    view: 16.0,
    body: r#"<rect x="2" y="2" width="5" height="5" rx="1" stroke="currentColor" fill="none"/><rect x="9" y="2" width="5" height="5" rx="1" stroke="currentColor" fill="none"/><rect x="2" y="9" width="5" height="5" rx="1" stroke="currentColor" fill="none"/><rect x="9" y="9" width="5" height="5" rx="1" stroke="currentColor" fill="none"/>"#,
};

// Why: the app's own menu is the three bars every desktop app opens its
// commands from; the kit has none.
pub static MENU: Icon = Icon {
    name: "sp-menu",
    view: 16.0,
    body: r#"<path d="M2.5 4H13.5M2.5 8H13.5M2.5 12H13.5" stroke="currentColor" stroke-linecap="round" fill="none"/>"#,
};

// Why: a row's own commands open from the three dots every desktop list
// uses; the kit has none.
pub static MORE: Icon = Icon {
    name: "sp-more",
    view: 16.0,
    body: r#"<circle cx="3.5" cy="8" r="1.25" fill="currentColor"/><circle cx="8" cy="8" r="1.25" fill="currentColor"/><circle cx="12.5" cy="8" r="1.25" fill="currentColor"/>"#,
};

// Why: adding a project is choosing a folder, the folder with a plus; the
// kit's folder alone reads as open, not add.
pub static FOLDER_PLUS: Icon = Icon {
    name: "sp-folder-plus",
    view: 16.0,
    body: r#"<path d="M1.5 4V12.5H14.5V5.5H7.5L6 3.5H2C1.7 3.5 1.5 3.7 1.5 4Z" stroke="currentColor" stroke-linejoin="round" fill="none"/><path d="M8 7.25V10.75M6.25 9H9.75" stroke="currentColor" stroke-linecap="round" fill="none"/>"#,
};

// Why: a phone is the handset with its home bar; the kit has none.
pub static PHONE: Icon = Icon {
    name: "sp-phone",
    view: 16.0,
    body: r#"<rect x="4.5" y="1.5" width="7" height="13" rx="1.5" stroke="currentColor" fill="none"/><path d="M7 12.25H9" stroke="currentColor" stroke-linecap="round" fill="none"/>"#,
};

// Why: a terminal is a window with a prompt and a cursor line; the kit's
// file marks read as documents.
pub static TERMINAL: Icon = Icon {
    name: "sp-terminal",
    view: 16.0,
    body: r#"<rect x="1.5" y="2.5" width="13" height="11" rx="1.5" stroke="currentColor" fill="none"/><path d="M4.5 6L6.75 8L4.5 10M8.5 10.5H11.5" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

// Why: the web is the globe with its equator and one meridian; the kit
// has none.
pub static GLOBE: Icon = Icon {
    name: "sp-globe",
    view: 16.0,
    body: r#"<circle cx="8" cy="8" r="6.5" stroke="currentColor" fill="none"/><path d="M1.5 8H14.5M8 1.5C10 3.5 10.5 5.75 10.5 8C10.5 10.25 10 12.5 8 14.5C6 12.5 5.5 10.25 5.5 8C5.5 5.75 6 3.5 8 1.5Z" stroke="currentColor" stroke-linejoin="round" fill="none"/>"#,
};

// Why: an instance is a server, two units with their status lights; a
// cloud would say someone else's machine.
pub static INSTANCE: Icon = Icon {
    name: "sp-instance",
    view: 16.0,
    body: r#"<rect x="2" y="2.5" width="12" height="4.5" rx="1" stroke="currentColor" fill="none"/><rect x="2" y="9" width="12" height="4.5" rx="1" stroke="currentColor" fill="none"/><circle cx="4.75" cy="4.75" r="0.75" fill="currentColor"/><circle cx="4.75" cy="11.25" r="0.75" fill="currentColor"/>"#,
};

// Why: governance is a pair of scales, a call weighed against the policy;
// the shield is an approval's and the server an instance's.
pub static SCALES: Icon = Icon {
    name: "sp-scales",
    view: 16.0,
    body: r#"<path d="M8 2.5V13.5M5 13.5H11M2.5 4.5H13.5" stroke="currentColor" stroke-linecap="round" fill="none"/><path d="M4 4.5L2 9.5C2 10.6 2.9 11.25 4 11.25C5.1 11.25 6 10.6 6 9.5L4 4.5ZM12 4.5L10 9.5C10 10.6 10.9 11.25 12 11.25C13.1 11.25 14 10.6 14 9.5L12 4.5Z" stroke="currentColor" stroke-linejoin="round" fill="none"/>"#,
};

// Why: a schedule is a clock face, a time the work is due; the circular
// arrow is a retry.
pub static CLOCK: Icon = Icon {
    name: "sp-clock",
    view: 16.0,
    body: r#"<circle cx="8" cy="8" r="6.5" stroke="currentColor" fill="none"/><path d="M8 4.5V8L10.5 9.5" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

// Why: an update is an arrow up in a ring, something to install; a circled
// cross beside a title reads as dismiss, and an update is not a failure.
pub static UPDATE: Icon = Icon {
    name: "sp-update",
    view: 16.0,
    body: r#"<circle cx="8" cy="8" r="6.5" stroke="currentColor" fill="none"/><path d="M8 11V5.25M5.5 7.5L8 5L10.5 7.5" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

// Why: Back is an arrow to the leading edge, a step returned to; the
// chevron alone is a pushed page's.
pub static ARROW_LEFT: Icon = Icon {
    name: "sp-arrow-left",
    view: 16.0,
    body: r#"<path d="M13 8H3M7.25 3.75L3 8L7.25 12.25" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

// Why: Messages is a speech bubble with its tail, so it reads apart from the
// inbox's tray and the agent's robot head.
pub static CHAT: Icon = Icon {
    name: "sp-chat",
    view: 16.0,
    body: r#"<path d="M2.5 3H13.5V11H7L4 13.5V11H2.5Z" stroke="currentColor" stroke-linejoin="round" fill="none"/>"#,
};

// Why: Members is two heads over their shoulders, the one place a person is
// drawn here; the kit has no people glyph.
pub static PEOPLE: Icon = Icon {
    name: "sp-people",
    view: 16.0,
    body: r#"<circle cx="6" cy="5.5" r="2.25" stroke="currentColor" fill="none"/><path d="M1.5 13C1.5 10.5 3.5 9 6 9C8.5 9 10.5 10.5 10.5 13" stroke="currentColor" stroke-linecap="round" fill="none"/><circle cx="11.25" cy="6" r="1.75" stroke="currentColor" fill="none"/><path d="M11.5 9.25C13.25 9.4 14.5 10.5 14.5 12.5" stroke="currentColor" stroke-linecap="round" fill="none"/>"#,
};
