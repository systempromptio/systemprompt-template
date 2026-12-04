//! One command of an action sheet, the Compact presentation of a menu.
//!
//! A leading glyph, the command's words and a touch-height row. A command that
//! destroys something is in the danger ink and stands apart under a rule; one
//! the sheet lists but cannot carry out now is drawn muted and takes no press.

use crate::grouped;
use crate::layout::hairline_rule;
use crate::theme::Tokens;
use crate::theme::rune::{El, Icon, Transition, icon, row, text};

type Attach = Box<dyn FnOnce(El) -> El>;

crate::opaque_debug!(ActionRow);

/// One command of an action sheet.
pub struct ActionRow {
    key: String,
    label: String,
    glyph: Option<&'static Icon>,
    danger: bool,
    // Why: `Some` on a choice of several: whether it is the one chosen.
    checked: Option<bool>,
    press: Option<Attach>,
}

impl ActionRow {
    #[must_use]
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            glyph: None,
            danger: false,
            checked: None,
            press: None,
        }
    }

    #[must_use]
    pub const fn glyph(mut self, glyph: &'static Icon) -> Self {
        self.glyph = Some(glyph);
        self
    }

    #[must_use]
    pub const fn danger(mut self, danger: bool) -> Self {
        self.danger = danger;
        self
    }

    // Why: a choice among several, a check at its trailing end when chosen.
    #[must_use]
    pub const fn checked(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
        self
    }

    #[must_use]
    pub fn on_press<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.press = Some(Box::new(move |e: El| e.on_press(f)));
        self
    }

    #[must_use]
    pub const fn is_danger(&self) -> bool {
        self.danger
    }

    #[must_use]
    pub fn rule_key(&self) -> String {
        format!("{}-rule", self.key)
    }

    pub fn build(self, t: &Tokens) -> El {
        let p = &t.phone;
        let (ink, mark) = match (&self.press, self.danger) {
            (None, _) => (p.text_tertiary, p.text_tertiary),
            (Some(_), true) => (t.kit.c.danger.fg, t.kit.c.danger.fg),
            (Some(_), false) => (p.text, t.kit.c.icon_muted),
        };
        let mut root = row()
            .key(self.key)
            .label(self.label.clone())
            .transition(Transition::none())
            .instant_changes()
            .w_full()
            .min_h(grouped::row_height(t))
            .radius(t.layout.control_radius)
            .gap(t.layout.space.sm)
            .center_y();
        if let Some(glyph) = self.glyph {
            root = root.child(
                icon(glyph, t.icons.md)
                    .key("glyph")
                    .color(mark)
                    .a11y_hidden(),
            );
        }
        root = root.child(
            text(self.label)
                .key("label")
                .font(t.kit.ty.body)
                .color(ink)
                .grow(1.0)
                .truncate()
                .a11y_hidden(),
        );
        if self.checked == Some(true) {
            root = root.child(
                icon(&crate::theme::rune_kit::glyphs::CHECK, t.icons.md)
                    .key("check")
                    .color(p.signal)
                    .a11y_hidden(),
            );
        }
        let Some(press) = self.press else {
            return root.role("text").disabled(true);
        };
        let root = match self.checked {
            Some(on) => root.role("menuitemcheckbox").checked(on),
            None => root.role("button"),
        };
        press(crate::motion::pressable(
            t,
            crate::focus::ring(
                t,
                root.focusable(true)
                    .hover(t.kit.c.hover)
                    .press_fill(p.pressed),
            ),
        ))
    }
}

// Why: Compact action sheets end in what destroys: the rows in the order
// given, a rule drawn once above the first destructive one that has rows
// before it.
#[must_use]
pub fn rows(t: &Tokens, commands: impl IntoIterator<Item = ActionRow>) -> Vec<El> {
    let mut drawn = Vec::new();
    let mut ruled = false;
    for command in commands {
        if command.is_danger() && !ruled && !drawn.is_empty() {
            drawn.push(hairline_rule(t, command.rule_key()));
            ruled = true;
        }
        drawn.push(command.build(t));
    }
    drawn
}
