//! The mention field drawn: the kit's text field with Rune's pills for the
//! mentions, so each draws as one token and Backspace takes it whole, and
//! under it the picker, the agent first and then the people whose names hold
//! the word typed after `@`. Up and Down move the active row, Return picks
//! it and Escape puts the picker away until the next `@`. Where the person
//! may only read, a note stands in the field's place.

use systemprompt_ui_theme::Tokens;
use systemprompt_ui_theme::rune::{El, KeyEvent, Tx, col, row, text};

use super::picker::{MentionChoice, MentionState, Person, keys, open_choices, pick};
use super::strings::MentionWords;
use crate::locale::{Catalogue, Locale};
use crate::size_class::SizeClass;
use crate::text_field::TextFieldProps;
use crate::typography::TextRole;

/// A field that takes mentions.
#[derive(Debug, Clone)]
pub struct MentionField {
    key: String,
    label: String,
    placeholder: String,
    people: Vec<Person>,
    agent: bool,
    locale: Locale,
    class: SizeClass,
    error: Option<String>,
    disabled: bool,
    read_only: bool,
}

impl MentionField {
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            placeholder: String::new(),
            people: Vec::new(),
            agent: true,
            locale: Locale::En,
            class: SizeClass::Regular,
            error: None,
            disabled: false,
            read_only: false,
        }
    }

    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    #[must_use]
    pub fn people(mut self, people: Vec<Person>) -> Self {
        self.people = people;
        self
    }

    #[must_use]
    pub const fn agent(mut self, agent: bool) -> Self {
        self.agent = agent;
        self
    }

    #[must_use]
    pub const fn locale(mut self, locale: Locale) -> Self {
        self.locale = locale;
        self
    }

    #[must_use]
    pub const fn size_class(mut self, class: SizeClass) -> Self {
        self.class = class;
        self
    }

    #[must_use]
    pub fn error(mut self, error: Option<String>) -> Self {
        self.error = error;
        self
    }

    #[must_use]
    pub const fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    #[must_use]
    pub const fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    fn agent_label(&self) -> Option<&'static str> {
        self.agent.then(|| MentionWords::Agent.text(self.locale))
    }

    pub fn view<S: 'static>(
        &self,
        t: &Tokens,
        state: &MentionState,
        access: fn(&mut S) -> &mut MentionState,
    ) -> El {
        let k = &t.kit;
        if self.read_only {
            return text(MentionWords::ReadOnly.text(self.locale))
                .key(format!("{}-note", self.key))
                .font(TextRole::Body.style(t, self.class))
                .color(k.c.text_muted)
                .wrap()
                .w_full();
        }
        let listed = if self.disabled {
            Vec::new()
        } else {
            open_choices(state, self.agent_label(), &self.people)
        };
        let active = state.active.min(listed.len().saturating_sub(1));
        let option = |i: usize| format!("{}-option-{i}", self.key);
        let (agent, people) = (self.agent_label(), self.people.clone());
        let names: Vec<String> = agent
            .map(str::to_owned)
            .into_iter()
            .chain(self.people.iter().map(|p| p.name.clone()))
            .collect();
        let field = TextFieldProps::new(self.key.clone(), self.label.clone())
            .placeholder(self.placeholder.clone())
            .error(self.error.clone())
            .disabled(self.disabled)
            .view_with(
                t,
                &state.edit,
                move |s: &mut S| &mut access(s).edit,
                |input| {
                    let input = input
                        .pill_colors(t.colors.interaction_selected, Some(k.c.text_accent))
                        .on_change(move |s: &mut S, _| access(s).active = 0)
                        .on_key(move |s: &mut S, ev: &KeyEvent, _: &mut Tx| {
                            keys(access(s), ev, agent, &people, &names)
                        });
                    if listed.is_empty() {
                        input
                    } else {
                        input.active_descendant(Some(option(active)))
                    }
                },
            );
        if listed.is_empty() {
            return col()
                .key(format!("{}-mention", self.key))
                .w_full()
                .child(field);
        }
        let s = &t.layout.space;
        let rows = listed
            .into_iter()
            .enumerate()
            .map(|item| self.option(t, item, active, access));
        let list = col()
            .key(format!("{}-list", self.key))
            .role("listbox")
            .label(MentionWords::List.text(self.locale))
            .w_full()
            .padding(s.xxs)
            .children(rows);
        let list = crate::surface::material(t, list, crate::surface::Material::Flyout);
        col()
            .key(format!("{}-mention", self.key))
            .w_full()
            .gap(s.xxs)
            .child(field)
            .child(crate::motion::flyout(t, crate::motion::still(list)))
    }

    fn option<S: 'static>(
        &self,
        t: &Tokens,
        (i, choice): (usize, MentionChoice),
        active: usize,
        access: fn(&mut S) -> &mut MentionState,
    ) -> El {
        let k = &t.kit;
        let s = &t.layout.space;
        let mut copy = col().gap(s.none).child(
            text(choice.label.clone())
                .font(TextRole::Body.style(t, self.class))
                .color(k.c.text_base),
        );
        if choice.agent {
            copy = copy.child(
                text(MentionWords::AgentHint.text(self.locale))
                    .font(TextRole::Caption.style(t, self.class))
                    .color(k.c.text_muted),
            );
        }
        let active = i == active;
        let line = row()
            .key(format!("{}-option-{i}", self.key))
            .role("option")
            .label(choice.label.clone())
            .focus_selected(active)
            .w_full()
            .min_h(self.class.row_height(t))
            .px(s.sm)
            .center_y()
            .radius(t.layout.control_radius)
            .hover_fill(k.c.layer_02)
            .child(copy)
            .on_press(move |st: &mut S| pick(access(st), &choice));
        let line = if active {
            line.fill(t.colors.interaction_selected)
        } else {
            line
        };
        crate::motion::pressable(t, line)
    }
}
