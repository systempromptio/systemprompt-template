//! The shell's chrome: one compact header row on the canvas (the drawer
//! toggle at a root, back on a pushed page, both icon-only with no box
//! around them; the title in one truncated line; a screen's own action as a
//! trailing icon (the inbox's mark all as read, a section's plus); a trailing
//! connection dot; a hairline under it only while content is scrolled beneath)
//! and the one connection strip, in the warning tone while it retries and the
//! danger tone while offline.

use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::layout::hairline;
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::notice::CONNECTION_STRIP_KEY;
use systemprompt_ui_components::theme::rune::{El, col, el, row, text};
use systemprompt_ui_components::theme::rune_kit::{glyphs as kit_glyphs, shell as kit_shell};
use systemprompt_ui_components::typography::{TextRole, role};
use systemprompt_ui_components::{glyphs, motion};
use systemprompt_ui_sections::conversation::naming::heading;
use systemprompt_ui_sections::conversation::transcript::Transcript;
use systemprompt_ui_sections::conversation::{Capability, ConversationIntent};
use systemprompt_ui_sections::notifications::NotificationIntent;
use systemprompt_ui_views::conversation::ConversationWords;

use super::Ctx;
use super::words::ShellWords as W;
use crate::clock::relative;
use crate::model::Connection;
use crate::route::Screen;
use crate::state::PhoneState;
use crate::state::remote::RemoteScreen;

pub const TOGGLE_KEY: &str = "toggle-drawer";
pub const BACK_KEY: &str = "back";
pub const PAGE_TITLE_KEY: &str = "page-title";
pub const CONNECTION_DOT_KEY: &str = "connection-dot";
pub const HEADER_RULE_KEY: &str = "header-rule";
pub const MARK_ALL_READ_KEY: &str = "mark-all-read";
pub const CONVERSATION_MENU_KEY: &str = "conversation-menu";
// Why: the flight id of a conversation the instance has not named yet: the
// agent on home's composer flies to the header of the chat a send opens.
pub(super) const NEW_CHAT_FLIGHT: &str = "new";

// Why: the id a page's title shares with the row (or the composer's agent)
// that opened it, so the title arrives from there (`motion::connected`).
fn flight(s: &PhoneState, screen: &Screen) -> Option<String> {
    match screen {
        Screen::Chat => s.conversation.open.as_ref().map(|open| {
            let named = open.conversation.as_ref();
            named.map_or_else(|| NEW_CHAT_FLIGHT.to_owned(), ToString::to_string)
        }),
        Screen::Run(id) => Some(id.to_string()),
        _ => None,
    }
}

// Why: the remote pages keep their own stack under one route, so the bar's
// way back on them pops that stack; its root shows the drawer toggle.
fn remote_pushed(s: &PhoneState, screen: &Screen) -> bool {
    *screen == Screen::Remote && s.remote.screen != RemoteScreen::Desktops
}

fn title(screen: &Screen, s: &PhoneState) -> String {
    let say = |words: W| words.text(s.locale).to_owned();
    match screen {
        Screen::SignIn => say(W::SignIn),
        Screen::Home => s.instance.clone().unwrap_or_else(|| say(W::Home)),
        Screen::Approvals => say(W::Approvals),
        Screen::Approval(_) => W::Request.text(s.locale).to_owned(),
        Screen::Runs => say(W::Runs),
        Screen::StartRun => say(W::StartRun),
        Screen::Schedules
        | Screen::NewSchedule
        | Screen::Schedule(_)
        | Screen::ScheduleCredentials => super::scheduled::title(s, screen),
        Screen::Run(_) => s.run.header.as_ref().map_or_else(
            || say(W::Run),
            |header| heading(&header.title, &header.agent).title,
        ),
        Screen::Chat => s
            .conversation
            .open
            .as_ref()
            .map_or_else(|| W::NewChat.text(s.locale).to_owned(), Transcript::heading),
        Screen::Inbox => W::Inbox.text(s.locale).to_owned(),
        Screen::Notice(_) => W::Notification.text(s.locale).to_owned(),
        Screen::Governance => say(W::Governance),
        Screen::Decision(_) => say(W::Decision),
        Screen::Brain => say(W::Brain),
        Screen::Fact(_) => say(W::Fact),
        Screen::Documents | Screen::Document(_) => super::drive::title(s, screen),
        Screen::Knowledge => super::knowledge::knowledge_title(s).to_owned(),
        Screen::KnowledgeDocument(_) => super::knowledge::reader_title(s),
        Screen::Preferences => say(W::Settings),
        Screen::Setting(section) => section.title_in(s.locale).to_owned(),
        Screen::Remote => super::remote::remote_title(&s.remote),
    }
}

fn leading(c: &Ctx<'_>, s: &PhoneState, screen: &Screen) -> Option<El> {
    let back = IconButtonProps::new(BACK_KEY, &glyphs::CHEVRON_LEFT, W::Back.text(s.locale))
        .kind(IconButtonKind::Ghost)
        .size(super::control(c.size));
    let button = if remote_pushed(s, screen) {
        back.view(c.t, |s: &mut PhoneState| s.remote.back())
    } else if screen.is_pushed() {
        back.view(c.t, |s: &mut PhoneState| {
            s.back();
        })
    } else if c.size.is_compact() {
        let waiting = s.waiting_approvals() + s.unread_notices();
        let open = W::OpenNavigation.text(s.locale);
        let label = if waiting > 0 {
            let count = waiting.to_string();
            W::LabelWaiting.say(s.locale, &[("label", open), ("count", &count)])
        } else {
            open.to_owned()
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

// Why: the open conversation's row, when the list holds it and the phone
// serves a change to it: the bar's title and its trailing control open
// that row's menu.
fn conversation_menu(s: &PhoneState, screen: &Screen) -> Option<ConversationIntent> {
    let open = s
        .conversation
        .open
        .as_ref()
        .filter(|_| *screen == Screen::Chat)?;
    let row = open.conversation.clone()?;
    let serves = [Capability::Rename, Capability::Archive, Capability::Delete]
        .into_iter()
        .any(|capability| s.conversation.can(capability));
    (serves && s.conversation.sessions.row(&row).is_some())
        .then_some(ConversationIntent::OpenMenu(row))
}

fn action(c: &Ctx<'_>, s: &PhoneState, screen: &Screen) -> Option<El> {
    if let Some(menu) = conversation_menu(s, screen) {
        let words = ConversationWords::SessionMenu.text(s.locale);
        let button = IconButtonProps::new(CONVERSATION_MENU_KEY, &glyphs::MORE, words)
            .kind(IconButtonKind::Ghost)
            .size(super::control(c.size))
            .view(c.t, move |s: &mut PhoneState| {
                s.conversation_intent(menu.clone());
            });
        return Some(super::touch(button, c));
    }
    if *screen != Screen::Inbox {
        return super::page_action::create(c, s, screen);
    }
    if s.unread_notices() == 0 {
        return None;
    }
    let button = IconButtonProps::new(
        MARK_ALL_READ_KEY,
        &kit_glyphs::CHECK,
        W::MarkAllRead.text(c.locale),
    )
    .kind(IconButtonKind::Ghost)
    .size(super::control(c.size))
    .view(c.t, |s: &mut PhoneState| {
        s.notice_intent(NotificationIntent::MarkAllRead);
    });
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
    let title = text(shown)
        .key(PAGE_TITLE_KEY)
        .font(c.t.headings.title)
        .color(p.text_strong)
        .role("heading")
        .level(1)
        .label(words)
        .truncate()
        .grow(1.0)
        .shrink()
        .min_w(sp.none);
    let title = match conversation_menu(s, screen) {
        Some(menu) => title.on_press(move |s: &mut PhoneState| {
            s.conversation_intent(menu.clone());
        }),
        None => title,
    };
    bar = bar.child(match flight(s, screen) {
        Some(id) => motion::connected(c.t, title, "header", &id).grow(1.0),
        None => title,
    });
    if let Some(button) = action(c, s, screen) {
        bar = bar.child(button);
    }
    bar = bar.child(dot(c, connection(s, screen)));
    col()
        .key("header")
        .w_full()
        .pt(c.insets.top)
        .fill(c.t.phone.canvas)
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
            let attempt = attempt.to_string();
            (
                W::ReconnectingTry.say(c.locale, &[("attempt", &attempt)]),
                k.warning,
            )
        },
        Connection::Offline => (W::OfflineWaits.text(c.locale).to_owned(), k.danger),
        Connection::Stale { since, why } => (
            W::ShownFrom.say(
                c.locale,
                &[("when", &relative(c.now, *since)), ("why", why)],
            ),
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
        Screen::Chat => &s.chat_connection,
        _ => &Connection::Online,
    };
    if *own == Connection::Online {
        &s.connection
    } else {
        own
    }
}
