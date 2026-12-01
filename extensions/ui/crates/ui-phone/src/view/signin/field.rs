//! A sign-in field: its label above, the text on the raised surface with
//! a hairline outline (danger when refused), and the refusal under it in
//! the danger ink, which the field also carries as its description.

use systemprompt_ui_components::feedback::Tone as Status;
use systemprompt_ui_components::focus;
use systemprompt_ui_components::theme::rune::{El, TextEdit, col, row, text, text_input};

use super::super::Ctx;

/// What a sign-in field shows besides its text.
pub struct Field {
    key: String,
    label: String,
    placeholder: String,
    problem: Option<String>,
}

impl Field {
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            placeholder: String::new(),
            problem: None,
        }
    }

    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    #[must_use]
    pub fn problem(mut self, problem: Option<String>) -> Self {
        self.problem = problem;
        self
    }

    pub fn view<S: 'static>(
        &self,
        c: &Ctx<'_>,
        edit: &TextEdit,
        on_edit: impl for<'a> Fn(&'a mut S) -> &'a mut TextEdit + 'static,
    ) -> El {
        let t = c.t;
        let p = &t.phone;
        let sp = &t.layout.space;
        let danger = Status::Danger.colors(t);
        let mut input = text_input(edit, t.kit.ty.body)
            .key(format!("{}-input", self.key))
            .label(self.label.clone())
            .placeholder(self.placeholder.clone(), p.text_tertiary)
            .caret(p.focus_ring, t.colors.selection)
            .color(p.text)
            .single_line()
            .on_edit(on_edit)
            .w_full();
        if let Some(why) = &self.problem {
            input = input.invalid(true).description(why.clone());
        }
        let outline = if self.problem.is_some() {
            danger.border
        } else {
            p.hairline
        };
        let boxed = row()
            .key(format!("{}-box", self.key))
            .w_full()
            .min_h(c.size.hit_target(t))
            .px(sp.md)
            .center_y()
            .radius(t.layout.control_radius)
            .fill(p.raised)
            .border(t.layout.hairline, outline)
            .child(input);
        let mut out = col()
            .key(self.key.clone())
            .w_full()
            .gap(sp.xs)
            .child(
                text(self.label.clone())
                    .font(t.kit.ty.text_small_medium)
                    .color(p.text_secondary)
                    .a11y_hidden(),
            )
            .child(focus::ring_within(t, boxed));
        if let Some(why) = &self.problem {
            out = out.child(
                text(why.clone())
                    .key(format!("{}-problem", self.key))
                    .font(t.kit.ty.text_small)
                    .color(danger.fg)
                    .wrap(),
            );
        }
        out
    }
}
