//! What the session header carries beyond core's header state when the host
//! wires it: the todo progress ("n of m" with the item in progress, absent
//! when the session wrote none) and the session menu at the trailing edge.

use systemprompt_models::session::transcript::{TodoLine, TodoProgress};
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, row, text};
use systemprompt_ui_components::typography::TextRole;
use systemprompt_ui_screens::session_header::HeaderState;

use super::header::{HeaderParts, session_header};
use super::session_menu::{MenuAt, MenuPlace, SessionMenu, menu_trigger, session_menu_at};
use super::{Dispatch, SizeClass, strings};

/// The header's extras: the todo list the session last wrote and the
/// session menu. Either left out is not drawn.
#[derive(Debug)]
pub struct HeaderExtras<'a, S> {
    pub todos: &'a [TodoLine],
    pub menu: Option<SessionMenu<'a, S>>,
    // Why: the chat's artifacts and where their intents go; the count is
    // drawn before the session menu and opens the list of them.
    pub artifacts: Option<ArtifactsHook<'a, S>>,
}

type ArtifactsHook<'a, S> = (
    &'a systemprompt_ui_sections::artifact::ArtifactState,
    fn(&mut S, systemprompt_ui_sections::artifact::ArtifactIntent),
);

impl<S> Clone for HeaderExtras<'_, S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S> Copy for HeaderExtras<'_, S> {}

// Why: a cancelled item is out of the plan, so it counts toward
// neither side of "n of m".
fn todo_progress_line(
    t: &Tokens,
    todos: &[TodoLine],
    size: SizeClass,
    locale: Locale,
) -> Option<El> {
    let planned = todos
        .iter()
        .filter(|l| l.status != TodoProgress::Cancelled)
        .count();
    if planned == 0 {
        return None;
    }
    let done = todos
        .iter()
        .filter(|l| l.status == TodoProgress::Completed)
        .count();
    let count = strings::todo_progress(locale, done, planned);
    let current = todos
        .iter()
        .find(|l| l.status == TodoProgress::InProgress)
        .map(|l| l.content.clone());
    let label = current
        .as_ref()
        .map_or_else(|| count.clone(), |item| strings::pair(locale, &count, item));
    let s = &t.layout.space;
    let muted = t.kit.c.text_muted;
    let mut line = row()
        .key("todo-progress")
        .role("status")
        .label(label.clone())
        .gap(s.xs)
        .center_y()
        .shrink()
        .min_w(s.none)
        .help(label)
        .child(
            text(count)
                .key("todo-count")
                .font(crate::look::tabular(TextRole::Meta.style(t, size)))
                .color(muted)
                .a11y_hidden(),
        );
    if let Some(item) = current {
        line = line.child(
            text(item)
                .key("todo-current")
                .font(TextRole::Meta.style(t, size))
                .color(muted)
                .shrink()
                .min_w(s.none)
                .truncate()
                .a11y_hidden(),
        );
    }
    Some(line)
}

// Why: the extras follow a ready session only; a loading or missing one
// has neither a plan nor anything to act on. The menu's popup goes to
// `layer`.
pub fn session_header_with<S: 'static>(
    t: &Tokens,
    parts: &HeaderParts<'_>,
    extras: HeaderExtras<'_, S>,
    (size, send): (SizeClass, Dispatch<S>),
    layer: &mut Vec<El>,
) -> El {
    let line = session_header(t, parts, size, send);
    if !matches!(parts.state, HeaderState::Ready(_)) {
        return line;
    }
    let mut line = line.children(todo_progress_line(t, extras.todos, size, parts.locale));
    if let Some((artifacts, artifact_send)) = extras.artifacts {
        let route = crate::inline_artifact::Route::Direct(artifact_send);
        let count = crate::inline_artifact::artifacts_count(
            t,
            parts.locale,
            artifacts,
            size,
            (route, layer),
        );
        line = line.children(count);
    }
    if let Some(menu) = extras.menu {
        let key = MenuPlace::Header.key(parts.session);
        let trigger = menu_trigger(t, &key, menu, size, (false, parts.locale));
        let at = MenuAt {
            place: MenuPlace::Header,
            id: parts.session,
            trigger,
            lead: Vec::new(),
            locale: parts.locale,
        };
        line = line.child(session_menu_at(t, at, menu, send, layer));
    }
    line
}
