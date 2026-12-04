//! The page's header: its title at the page step (the section step in a
//! pane or on a phone), one line on what the page holds, and its actions at
//! the trailing edge. The words keep a reading width beside the actions;
//! where the column cannot give them that, the actions move to a line of
//! their own under the words, so the description wraps to the column and
//! never leaves a word stranded beside the buttons.

use super::{Place, is_tight};
use crate::locale::{Catalogue, Locale};
use crate::size_class::SizeClass;
use crate::theme::Tokens;
use crate::theme::rune::{El, col, row};
use crate::typography;

use super::strings::PageWords;

// Why: the least width the title and description keep beside the actions;
// a narrower column puts the actions on the next line instead.
const WORDS_LEAST: f32 = 360.0;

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
        if self.title.is_empty() && self.description.is_none() {
            return row().key(format!("{key}-header")).w_full().children(
                (!actions.is_empty()).then(|| {
                    row()
                        .key(format!("{key}-actions"))
                        .role("group")
                        .label(PageWords::Actions.text(self.locale))
                        .gap(s.xs)
                        .center_y()
                        .children(actions)
                }),
            );
        }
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
        let tight = is_tight(self.place, self.size);
        let words = col()
            .key(format!("{key}-heading"))
            .grow(1.0)
            .shrink()
            .min_w(if tight { s.none } else { WORDS_LEAST })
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
        if tight {
            return col()
                .key(format!("{key}-header"))
                .w_full()
                .gap(s.sm)
                .items_start()
                .child(words)
                .children(trailing);
        }
        row()
            .key(format!("{key}-header"))
            .w_full()
            .gaps(s.sm, s.md)
            .items_start()
            .flex_wrap()
            .child(words)
            .children(trailing)
    }
}
