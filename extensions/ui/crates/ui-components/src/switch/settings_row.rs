//! A switch as a settings row: the label over its description on the
//! leading side and the switch trailing, at the row's edge. The one place a
//! settings page lays a switch out, so a row reads the same in every card.

use systemprompt_ui_theme::Tokens;
use systemprompt_ui_theme::rune::{El, col, row};

use super::SwitchProps;
use crate::size_class::SizeClass;
use crate::typography;

impl SwitchProps {
    // Why: the kit's switch draws under a touch target; at Compact its hit
    // area grows to the size class's target around the track, which keeps
    // its drawn size at the row's trailing edge.
    fn touch<S: 'static>(
        &self,
        tokens: &Tokens,
        size: SizeClass,
        on_toggle: impl Fn(&mut S) + 'static,
    ) -> El {
        let control = self.build(tokens, on_toggle, true);
        if !size.is_compact() {
            return control;
        }
        let target = size.hit_target(tokens);
        control.min_w(target).min_h(target).justify_end()
    }

    /// The switch as a row of `size`: its words, label over description,
    /// grow to fill the row and the switch sits at the trailing edge. The
    /// switch keeps the props' key, so it is still what a press and focus
    /// reach; the row is keyed `<key>-row`.
    pub fn row<S: 'static>(
        &self,
        tokens: &Tokens,
        size: SizeClass,
        on_toggle: impl Fn(&mut S) + 'static,
    ) -> El {
        let s = &tokens.layout.space;
        let words = col()
            .key(format!("{}-words", self.key))
            .grow(1.0)
            .shrink()
            .min_w(s.none)
            .gap(s.xxs)
            .child(
                typography::body(tokens, size, self.label.clone())
                    .wrap()
                    .a11y_hidden(),
            )
            .children(self.description.as_ref().map(|d| {
                typography::meta(tokens, size, d.clone())
                    .key(format!("{}-description", self.key))
                    .wrap()
                    .a11y_hidden()
            }));
        row()
            .key(format!("{}-row", self.key))
            .w_full()
            .min_h(size.row_height(tokens))
            .py(s.xs)
            .gap(s.md)
            .center_y()
            .child(words)
            .child(self.touch(tokens, size, on_toggle))
    }
}
