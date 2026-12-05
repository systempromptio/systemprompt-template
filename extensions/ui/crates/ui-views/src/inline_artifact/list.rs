//! The conversation header's count of the chat's artifacts, and the list it
//! opens: each artifact in the order it first appeared, with its kind and
//! version; choosing one closes the list and brings its block into view.

use systemprompt_ui_components::chip::Chip;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::popover::Popover;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row, text};
use systemprompt_ui_components::typography::{self, TextRole};
use systemprompt_ui_sections::artifact::{Artifact, ArtifactIntent, ArtifactSay, ArtifactState};

use super::convert::kind_word;
use super::host::Route;
use super::keys::{ARTIFACTS_COUNT_KEY, ARTIFACTS_LIST_KEY, list_row_key};

// Why: the list's popup mounts in `layer`; none is drawn while the chat
// holds no artifact.
pub fn artifacts_count<S: 'static>(
    t: &Tokens,
    locale: Locale,
    state: &ArtifactState,
    size: SizeClass,
    send: Route<S>,
    layer: &mut Vec<El>,
) -> Option<El> {
    let n = state.count();
    if n == 0 {
        return None;
    }
    let word = if n == 1 {
        ArtifactSay::CountOne
    } else {
        ArtifactSay::Count
    };
    let label = word.say(locale, &[("n", &n.to_string())]);
    let trigger = Chip::new(ARTIFACTS_COUNT_KEY, label)
        .selected(state.list_open)
        .size_class(size)
        .on_press(move |s: &mut S| send.go(s, ArtifactIntent::ToggleList))
        .build(t);
    let title = ArtifactSay::ListTitle.text(locale);
    let mut popover = Popover::new(ARTIFACTS_LIST_KEY, trigger)
        .title(title)
        .open(state.list_open)
        .on_close(move |s: &mut S| send.go(s, ArtifactIntent::CloseList));
    if state.list_open {
        let mut rows = col()
            .key(format!("{ARTIFACTS_LIST_KEY}-rows"))
            .role("list")
            .gap(t.layout.space.xxs);
        for art in state.order.iter().filter_map(|id| state.get(id)) {
            rows = rows.child(entry(t, (locale, size), art, send));
        }
        popover = popover.child(rows);
    }
    Some(popover.build(t, layer))
}

fn entry<S: 'static>(
    t: &Tokens,
    (locale, size): (Locale, SizeClass),
    art: &Artifact,
    send: Route<S>,
) -> El {
    let s = &t.layout.space;
    let version = ArtifactSay::Version.say(locale, &[("n", &art.version.to_string())]);
    let facts = format!("{}, {version}", kind_word(art.kind).text(locale));
    let id = art.id.clone();
    row()
        .key(list_row_key(&art.id.0))
        .role("button")
        .label(art.title.clone())
        .description(facts.clone())
        .focusable(true)
        .min_h(crate::look::hit(t, size))
        .px(s.sm)
        .gap(s.sm)
        .center_y()
        .radius(t.layout.control_radius)
        .on_press(move |state: &mut S| send.go(state, ArtifactIntent::ShowFromList(id.clone())))
        .child(
            text(art.title.clone())
                .font(TextRole::Body.style(t, size))
                .color(t.kit.c.text_base)
                .grow(1.0)
                .shrink()
                .min_w(s.none)
                .truncate()
                .a11y_hidden(),
        )
        .child(typography::meta(t, size, facts).a11y_hidden())
}
