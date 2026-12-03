//! The page's header: its title at the page step (the section step in a
//! pane or on a phone), one line on what the page holds, and its actions at
//! the trailing edge. The words take the room the actions leave and wrap
//! inside it, so a long description wraps to the column instead of running
//! past it.

use super::{Place, is_tight};
use crate::locale::{Catalogue, Locale};
use crate::size_class::SizeClass;
use crate::theme::Tokens;
use crate::theme::rune::{El, col, row};
use crate::typography;

use super::strings::PageWords;

pub(super) struct PageHeader<'a> {
    pub key: &'a str,
    pub title: &'a str,
    pub description: Option<&'a str>,
    pub place: Place,
    pub size: SizeClass,
    pub focusable: bool,
    pub locale: Locale,
}

impl PageHeader<'_> {
    pub(super) fn build(self, t: &Tokens, actions: Vec<El>) -> El {
        let s = &t.layout.space;
        let key = self.key;
        let title = if is_tight(self.place, self.size) {
            typography::section_title(t, self.size, self.title)
        } else {
            typography::page_title(t, self.size, self.title)
        };
        let mut title = title
            .key(format!("{key}-title"))
            .role("heading")
            .level(1)
            .label(self.title.to_owned())
            .wrap();
        if self.focusable {
            title = title.focusable(true);
        }
        let words = col()
            .key(format!("{key}-heading"))
            .grow(1.0)
            .shrink()
            .min_w(s.none)
            .gap(s.xxs)
            .child(title)
            .children(self.description.map(|line| {
                typography::meta(t, self.size, line)
                    .key(format!("{key}-description"))
                    .w_full()
                    .wrap()
            }));
        let trailing = (!actions.is_empty()).then(|| {
            row()
                .key(format!("{key}-actions"))
                .role("group")
                .label(PageWords::Actions.text(self.locale))
                .gap(s.xs)
                .center_y()
                .children(actions)
        });
        row()
            .key(format!("{key}-header"))
            .w_full()
            .gap(s.md)
            .items_start()
            .child(words)
            .children(trailing)
    }
}
