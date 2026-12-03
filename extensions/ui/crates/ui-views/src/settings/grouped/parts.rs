//! The pieces every grouped Settings page is made of: a group (a quiet
//! header, a card of rows, a footnote), and the rows a group holds: a fact,
//! a way into a page, a choice shown as a checked row, a switch, an action
//! and the reason something is not there.

use systemprompt_ui_components::grouped::{self, GroupedCard, GroupedRow};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::typography::TextRole;
use systemprompt_ui_components::theme::rune::{Color, El, Icon, col, icon, text};
use systemprompt_ui_components::theme::rune_kit::glyphs as kit_glyphs;
use systemprompt_ui_sections::settings::{
    Change, Held, SettingsIntent, SettingsProblem, SettingsState,
};

use super::Send;
use super::words::PageWords;

/// One group of a page: its rows on a card, with the words around them.
pub(super) struct Group<'a> {
    pub key: &'a str,
    pub header: Option<&'a str>,
    pub rows: Vec<El>,
    pub note: Option<String>,
    // Why: the side of the rows' leading element, which the rule clears.
    pub leading: Option<f32>,
}

impl<'a> Group<'a> {
    pub(super) const fn new(key: &'a str, rows: Vec<El>) -> Self {
        Self {
            key,
            header: None,
            rows,
            note: None,
            leading: None,
        }
    }

    pub(super) const fn header(mut self, header: &'a str) -> Self {
        self.header = Some(header);
        self
    }

    pub(super) fn note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }

    pub(super) const fn leading(mut self, side: f32) -> Self {
        self.leading = Some(side);
        self
    }

    pub(super) fn draw(self, t: &Tokens) -> El {
        let s = &t.layout.space;
        let key = self.key;
        col()
            .key(format!("group-{key}"))
            .w_full()
            .gap(s.xs)
            .children(
                self.header
                    .map(|words| grouped::section_label(t, format!("group-{key}-label"), words)),
            )
            .child(
                GroupedCard::new(format!("group-{key}-card"), grouped::inset(t, self.leading))
                    .rows(self.rows)
                    .build(t),
            )
            .children(
                self.note
                    .map(|words| footnote(t, format!("group-{key}-note"), words)),
            )
    }
}

pub(super) fn footnote(t: &Tokens, key: String, words: String) -> El {
    text(words)
        .key(key)
        .font(TextRole::Caption.style(t, SizeClass::Compact))
        .color(t.phone.text_tertiary)
        .wrap()
        .w_full()
        .px(t.layout.space.md)
}

pub(super) fn fact(t: &Tokens, l: Locale, key: &str, name: &str, value: &str) -> El {
    GroupedRow::new(format!("fact-{key}"), name)
        .meta(value)
        .label(PageWords::Fact.say(l, &[("name", name), ("value", value)]))
        .build(t)
}

pub(super) fn glyph(t: &Tokens, glyph: &'static Icon, ink: Color) -> El {
    icon(glyph, t.icons.md)
        .key("glyph")
        .color(ink)
        .a11y_hidden()
}

/// A choice among a group's rows: its words and whether it is the one held.
pub(super) struct Choice<'a> {
    pub key: String,
    pub title: &'a str,
    pub about: Option<&'a str>,
    pub chosen: bool,
}

// Why: a radio on a phone is a row with a check at its trailing edge; the
// whole row is the target.
pub(super) fn choice<S: 'static>(
    t: &Tokens,
    l: Locale,
    choice: &Choice<'_>,
    on_press: impl Fn(&mut S) + 'static,
) -> El {
    let mut row = GroupedRow::new(choice.key.clone(), choice.title);
    if let Some(about) = choice.about {
        row = row.subtitle(about);
    }
    if choice.chosen {
        row = row
            .label(PageWords::Checked.say(l, &[("name", choice.title)]))
            .trailing(glyph(t, &kit_glyphs::CHECK, t.kit.c.text_accent).key("check"));
    }
    row.on_press(on_press)
        .build(t)
        .role("radio")
        .checked(choice.chosen)
}

pub(super) fn switch<S: 'static>(
    t: &Tokens,
    key: &str,
    (title, about): (&str, Option<&str>),
    on: bool,
    on_press: impl Fn(&mut S) + 'static,
) -> El {
    let mut row = GroupedRow::new(key, title);
    if let Some(about) = about {
        row = row.subtitle(about);
    }
    row.trailing(grouped::toggle(t, on))
        .on_press(on_press)
        .build(t)
        .role("switch")
        .checked(on)
}

// Why: an action is a row in the accent ink, a destructive one in the
// danger ink; neither has a chevron, since it opens no page.
pub(super) fn action<S: 'static>(
    t: &Tokens,
    key: &str,
    title: &str,
    ink: Color,
    on_press: impl Fn(&mut S) + 'static,
) -> El {
    GroupedRow::new(key, title)
        .title_ink(ink)
        .on_press(on_press)
        .build(t)
}

pub(super) fn said(t: &Tokens, key: &str, role: &'static str, words: String) -> El {
    let s = &t.layout.space;
    grouped::frame(t, key.to_owned())
        .role(role)
        .label(words.clone())
        .py(s.sm)
        .child(
            text(words)
                .key("words")
                .font(TextRole::Body.style(t, SizeClass::Compact))
                .color(t.phone.text_secondary)
                .wrap()
                .grow(1.0)
                .shrink()
                .min_w(s.none)
                .a11y_hidden(),
        )
}

pub(super) fn loading(t: &Tokens, l: Locale, key: &str) -> El {
    let row = said(
        t,
        "loading",
        "status",
        PageWords::Loading.text(l).to_owned(),
    )
    .busy(true);
    Group::new(key, vec![row]).draw(t)
}

// Why: a page the host could not give says why in its place; what is only
// withheld cannot be retried, anything else can.
pub(super) fn refused<S: 'static>(
    t: &Tokens,
    state: &SettingsState,
    key: &str,
    problem: SettingsProblem,
    send: Send<S>,
) -> El {
    let mut rows = vec![said(t, "reason", "status", state.problem_text(problem))];
    if !matches!(problem, SettingsProblem::Withheld { .. }) {
        rows.push(action(
            t,
            "retry",
            PageWords::Retry.text(state.locale),
            t.kit.c.text_accent,
            move |st: &mut S| send(st, SettingsIntent::Retry),
        ));
    }
    Group::new(key, rows).draw(t)
}

// Why: a page draws its facts once they are held; until then it says it is
// loading, and a page the host refused says why.
pub(super) fn held<S: 'static, T>(
    t: &Tokens,
    state: &SettingsState,
    facts: &Held<T>,
    send: Send<S>,
    draw: impl FnOnce(&T) -> Vec<El>,
) -> Vec<El> {
    match facts {
        Held::Ready(facts) => draw(facts),
        Held::Refused(problem) => vec![refused(t, state, "refused", *problem, send)],
        Held::Unread | Held::Reading => vec![loading(t, state.locale, "loading")],
    }
}

pub(super) fn set<S: 'static>(send: Send<S>, change: Change) -> impl Fn(&mut S) + 'static {
    move |st: &mut S| send(st, SettingsIntent::Set(change.clone()))
}

pub(super) fn press<S: 'static>(
    send: Send<S>,
    intent: SettingsIntent,
) -> impl Fn(&mut S) + 'static {
    move |st: &mut S| send(st, intent.clone())
}
