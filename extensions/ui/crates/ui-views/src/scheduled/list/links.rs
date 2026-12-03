//! The links under the Scheduled title to the pages the list has no press
//! for (Runs and Plans): two Ghost buttons in a group, each a touch target at
//! Compact. Neither page is the one showing, so neither is marked current.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, row};

/// One link: its key, its words and what a press does to the host's state.
#[derive(Debug)]
pub struct PageLink<S> {
    pub key: &'static str,
    pub label: &'static str,
    pub press: fn(&mut S),
}

impl<S> Clone for PageLink<S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S> Copy for PageLink<S> {}

#[must_use]
pub fn page_links<S: 'static>(
    t: &Tokens,
    (key, group): (&'static str, &str),
    links: &[PageLink<S>],
    size: SizeClass,
) -> El {
    let hit = crate::look::hit(t, size);
    row()
        .key(key)
        .role("group")
        .label(group)
        .gap(t.layout.space.xs)
        .center_y()
        .children(links.iter().map(|link| {
            let press = link.press;
            ButtonProps::new(link.key, link.label)
                .kind(ButtonKind::Ghost)
                .view(t, press)
                .min_h(hit)
        }))
}
