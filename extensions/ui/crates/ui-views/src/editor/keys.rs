//! The slash menu's and the mention picker's lists and the keys that move,
//! pick and close them: filtered as the reader types, wrapping at the ends.

use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::mention_field::Person;
use systemprompt_ui_components::theme::rune::{Key, KeyEvent};

use super::EditorIntent;
use super::model::{BlockStyle, CaretMenu, EditorChrome, Insertion};
use super::words::ChromeWords as W;
use crate::transcript::RowRef;

/// A row of the slash menu: a block style or a block to insert.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlashItem {
    Style(BlockStyle),
    Insert(Insertion),
}

impl SlashItem {
    pub(super) const fn word(self) -> W {
        match self {
            Self::Style(style) => style.word(),
            Self::Insert(insert) => insert.word(),
        }
    }

    pub(super) const fn slug(self) -> &'static str {
        match self {
            Self::Style(style) => style.slug(),
            Self::Insert(insert) => insert.slug(),
        }
    }

    pub(super) const fn intent(self) -> EditorIntent {
        match self {
            Self::Style(style) => EditorIntent::SetStyle(style),
            Self::Insert(insert) => EditorIntent::Insert(insert),
        }
    }
}

// Why: the web menu filters on the label, in the reader's language.
#[must_use]
pub fn slash_items(query: &str, locale: Locale) -> Vec<SlashItem> {
    let q = query.trim().to_lowercase();
    BlockStyle::ALL
        .into_iter()
        .map(SlashItem::Style)
        .chain(Insertion::ALL.into_iter().map(SlashItem::Insert))
        .filter(|item| item.word().text(locale).to_lowercase().contains(&q))
        .collect()
}

#[must_use]
pub fn mention_people<'a>(query: &str, people: &'a [Person]) -> Vec<&'a Person> {
    let q = query.trim().to_lowercase();
    people
        .iter()
        .filter(|p| p.name.to_lowercase().contains(&q))
        .collect()
}

fn open_len(chrome: &EditorChrome) -> Option<usize> {
    if let Some(menu) = &chrome.slash {
        return Some(slash_items(&menu.query, chrome.locale).len());
    }
    chrome
        .mention
        .as_ref()
        .map(|menu| mention_people(&menu.query, &chrome.people).len())
}

fn picked(chrome: &EditorChrome) -> Option<EditorIntent> {
    if let Some(CaretMenu { query, active, .. }) = &chrome.slash {
        return slash_items(query, chrome.locale)
            .get(*active)
            .map(|item| item.intent());
    }
    let CaretMenu { query, active, .. } = chrome.mention.as_ref()?;
    mention_people(query, &chrome.people)
        .get(*active)
        .map(|p| EditorIntent::PickPerson(RowRef(p.id.clone())))
}

// Why: a key the open menu takes, or none, so the caret's field keeps it.
// The caret's text field must ask this in its own key handler, before it
// moves its caret: a focused field keeps Up, Down and Escape to itself.
#[must_use]
pub fn menu_key(chrome: &EditorChrome, ev: &KeyEvent) -> Option<EditorIntent> {
    let len = open_len(chrome)?;
    match ev.key {
        Key::Up if len > 0 => Some(EditorIntent::MenuUp),
        Key::Down if len > 0 => Some(EditorIntent::MenuDown),
        Key::Enter | Key::Tab if len > 0 => Some(EditorIntent::MenuPick),
        Key::Escape => Some(EditorIntent::MenuClose),
        _ => None,
    }
}

impl EditorChrome {
    fn step_menu(&mut self, down: bool) {
        let Some(len) = open_len(self).filter(|n| *n > 0) else {
            return;
        };
        let Some(menu) = self.slash.as_mut().or(self.mention.as_mut()) else {
            return;
        };
        let at = menu.active.min(len - 1);
        menu.active = if down {
            (at + 1) % len
        } else {
            (at + len - 1) % len
        };
    }

    fn close_menus(&mut self) {
        self.slash = None;
        self.mention = None;
        self.styles_open = false;
        self.more_open = false;
    }

    // Why: the host runs every intent through here first. The chrome's own
    // (moving and closing menus, opening the style list or More) end here;
    // the rest come back for the host to run on the document, a menu pick
    // as the row it names, with every menu closed.
    pub fn take(&mut self, intent: EditorIntent) -> Option<EditorIntent> {
        match intent {
            EditorIntent::MenuUp | EditorIntent::MenuDown => {
                self.step_menu(intent == EditorIntent::MenuDown);
                None
            },
            EditorIntent::MenuPick => {
                let choice = picked(self);
                self.close_menus();
                choice
            },
            EditorIntent::MenuClose => {
                self.close_menus();
                None
            },
            EditorIntent::ToggleStyles => {
                self.styles_open = !self.styles_open;
                self.more_open = false;
                None
            },
            EditorIntent::ToggleMore => {
                self.more_open = !self.more_open;
                self.styles_open = false;
                None
            },
            other => {
                self.close_menus();
                Some(other)
            },
        }
    }
}
