//! The shell's chrome: one compact header row on the canvas (the drawer
//! toggle at a root, back on a pushed page, both icon-only with no box
//! around them; the title in one truncated line; a screen's own action as a
//! trailing icon (the inbox's mark all as read); a trailing connection dot;
//! a hairline under it only while content is scrolled beneath) and the one
//! connection strip, in the warning tone while it retries and the danger
//! tone while offline.

use systemprompt_ui_components::glyphs;
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::layout::hairline;
use systemprompt_ui_components::notice::CONNECTION_STRIP_KEY;
use systemprompt_ui_components::theme::rune::{Color, El, col, el, row, text};
use systemprompt_ui_components::theme::rune_kit::{glyphs as kit_glyphs, shell as kit_shell};
use systemprompt_ui_components::typography::{TextRole, role};

use super::Ctx;
use crate::clock::relative;
use crate::model::Connection;
use crate::route::Screen;
use crate::state::{Intent, PhoneState};

pub const TOGGLE_KEY: &str = "toggle-drawer";
pub const BACK_KEY: &str = "back";
pub const PAGE_TITLE_KEY: &str = "page-title";
pub const CONNECTION_DOT_KEY: &str = "connection-dot";
pub const HEADER_RULE_KEY: &str = "header-rule";
pub const MARK_ALL_READ_KEY: &str = "mark-all-read";

fn title(screen: &Screen, s: &PhoneState) -> String {
    match screen {
        Screen::SignIn => "Sign in".to_owned(),
        Screen::Home => s.instance.clone().unwrap_or_else(|| "Home".to_owned()),
        Screen::Approvals => "Approvals".to_owned(),
        Screen::Approval(_) => "Request".to_owned(),
        Screen::Runs => "Runs".to_owned(),
        Screen::StartRun => "Start a run".to_owned(),
        Screen::Schedules => "Schedules".to_owned(),
        Screen::NewSchedule => "New schedule".to_owned(),
        Screen::Schedule(id) => super::schedule::title(s, id),
        Screen::Run(_) => s
            .run
            .header
            .as_ref()
            .map_or_else(|| "Run".to_owned(), |header| header.title.clone()),
        Screen::Chat => {
            if s.chat.open {
                s.chat.agent.clone()
            } else {
                "New chat".to_owned()
            }
        },
        Screen::Inbox => "Inbox".to_owned(),
        Screen::Documents => "Documents".to_owned(),
        Screen::Document(_) => s.document.name.clone(),
        Screen::Library => super::library::library_title(s).to_owned(),
        Screen::LibraryDocument(_) => super::library::reader_title(s),
        Screen::Knowledge => super::knowledge::knowledge_title(s).to_owned(),
        Screen::KnowledgeDocument(_) => super::knowledge::reader_title(s),
        Screen::Preferences => "Settings".to_owned(),
        Screen::Setting(section) => section.title().to_owned(),
        Screen::Remote => super::remote::remote_title(&s.remote),
    }
}

fn leading(c: &Ctx<'_>, s: &PhoneState, screen: &Screen) -> Option<El> {
    let button = if screen.is_pushed() {
        IconButtonProps::new(BACK_KEY, &glyphs::CHEVRON_LEFT, "Back")
            .kind(IconButtonKind::Ghost)
            .size(super::control(c.size))
            .view(c.t, |s: &mut PhoneState| {
                s.back();
            })
    } else if c.size.is_compact() {
        let waiting = s.approvals.pending.len() + s.inbox.unread as usize;
        let label = if waiting > 0 {
            format!("Open navigation, {waiting} waiting")
        } else {
            "Open navigation".to_owned()
        };
        IconButtonProps::new(TOGGLE_KEY, &kit_shell::SIDEBAR, label)
            .kind(IconButtonKind::Ghost)
            .size(super::control(c.size))
            .expanded(s.drawer.is_open())
            .view(c.t, PhoneState::toggle_drawer)
    } else {
        return None;
    };
    Some(super::touch(button, c))
}

fn action(c: &Ctx<'_>, s: &PhoneState, screen: &Screen) -> Option<El> {
    if *screen != Screen::Inbox || s.inbox.unread == 0 {
        return None;
    }
    let button = IconButtonProps::new(MARK_ALL_READ_KEY, &kit_glyphs::CHECK, "Mark all as read")
        .kind(IconButtonKind::Ghost)
        .size(super::control(c.size))
        .view(c.t, |s: &mut PhoneState| s.send(Intent::MarkAllRead));
    Some(super::touch(button, c))
}

fn dot(c: &Ctx<'_>, connection: &Connection) -> El {
    let k = &c.t.kit.c;
    let fill = match connection {
        Connection::Online => k.success.icon,
        Connection::Reconnecting { .. } | Connection::Stale { .. } => k.warning.icon,
        Connection::Offline => k.danger.icon,
    };
    let sp = &c.t.layout.space;
    let hit = c.size.hit_target(c.t);
    row()
        .key("connection")
        .min_w(hit)
        .min_h(hit)
        .center()
        .a11y_hidden()
        .child(
            el().key(CONNECTION_DOT_KEY)
                .w(sp.sm)
                .h(sp.sm)
                .radius(c.t.layout.radius_full)
                .fill(fill),
        )
}

// Why: The ground a screen is drawn on, which the header continues: grouped
// screens sit on the grouped canvas, the conversation and Home on the plain
// one.
pub(super) const fn ground(c: &Ctx<'_>, screen: &Screen) -> Color {
    let p = &c.t.phone;
    match screen {
        Screen::Home | Screen::Chat => p.canvas,
        _ => p.grouped_canvas,
    }
}

pub(super) fn header(c: &Ctx<'_>, s: &PhoneState, screen: &Screen) -> El {
    let sp = &c.t.layout.space;
    let p = &c.t.phone;
    let mut bar = row()
        .key("header-row")
        .w_full()
        .min_h(c.size.hit_target(c.t))
        .px(sp.xs)
        .gap(sp.xs)
        .center_y();
    match leading(c, s, screen) {
        Some(button) => bar = bar.child(button),
        None => bar = bar.pl(sp.md),
    }
    let words = title(screen, s);
    // Why: Home's greeting is its heading; the instance name stays only for
    // VoiceOver so the page still announces where it is.
    let shown = if matches!(screen, Screen::Home) {
        String::new()
    } else {
        words.clone()
    };
    bar = bar.child(
        text(shown)
            .key(PAGE_TITLE_KEY)
            .font(c.t.headings.title)
            .color(p.text_strong)
            .role("heading")
            .level(1)
            .label(words)
            .truncate()
            .grow(1.0)
            .shrink(),
    );
    if let Some(button) = action(c, s, screen) {
        bar = bar.child(button);
    }
    bar = bar.child(dot(c, connection(s, screen)));
    col()
        .key("header")
        .w_full()
        .pt(c.insets.top)
        .fill(ground(c, screen))
        .child(bar)
        .child(
            el().key(HEADER_RULE_KEY)
                .w_full()
                .h(hairline(c.t))
                .fill(p.hairline)
                .live_opacity(&s.scrolled)
                .a11y_hidden(),
        )
}

pub(super) fn strip(c: &Ctx<'_>, connection: &Connection) -> Option<El> {
    let k = &c.t.kit.c;
    let (message, tone) = match connection {
        Connection::Online => return None,
        Connection::Reconnecting { attempt } => {
            (format!("Reconnecting (try {attempt})"), k.warning)
        },
        Connection::Offline => (
            "Offline. Actions wait until the instance is back.".to_owned(),
            k.danger,
        ),
        Connection::Stale { since, why } => (
            format!("Shown from {}. {why}", relative(c.now, *since)),
            k.warning,
        ),
    };
    let sp = &c.t.layout.space;
    Some(
        row()
            .key(CONNECTION_STRIP_KEY)
            .role("status")
            .label(message.clone())
            .w_full()
            .px(sp.md)
            .py(sp.xs)
            .center_y()
            .fill(tone.bg)
            .border_sides([sp.none, sp.none, hairline(c.t), sp.none], tone.border)
            .child(
                role(c.t, c.size, TextRole::BodyStrong, message)
                    .key("message")
                    .color(tone.fg)
                    .truncate()
                    .a11y_hidden(),
            ),
    )
}

pub(super) fn connection<'a>(s: &'a PhoneState, screen: &Screen) -> &'a Connection {
    let own = match screen {
        Screen::Run(_) => &s.run.connection,
        Screen::Chat => &s.chat.connection,
        _ => &Connection::Online,
    };
    if *own == Connection::Online {
        &s.connection
    } else {
        own
    }
}
