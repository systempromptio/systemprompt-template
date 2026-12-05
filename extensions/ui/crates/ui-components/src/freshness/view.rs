//! The badge drawn: the line, the refresh control beside it (under it at
//! Compact, where it spans the width as a touch target) and the reason a
//! read failed under both.

use super::strings::FreshnessWords;
use super::{Fresh, FreshnessBadge};
use crate::button::{ButtonKind, ButtonProps, ButtonSize, fit};
use crate::locale::{Catalogue, Locale};
use crate::size_class::SizeClass;
use crate::theme::Tokens;
use crate::theme::rune::{El, col, row, text};
use crate::typography::{TextRole, caption};

impl FreshnessBadge {
    pub fn build<S: 'static>(
        self,
        t: &Tokens,
        size: SizeClass,
        locale: Locale,
        on_refresh: impl Fn(&mut S) + Clone + 'static,
    ) -> El {
        let s = &t.layout.space;
        let words = self.line(locale);
        let ink = if self.state == Fresh::Failed {
            t.kit.c.danger.fg
        } else {
            TextRole::Meta.ink(t)
        };
        let line = text(words.clone())
            .key(format!("{}-line", self.key))
            .role("text")
            .label(words)
            .font(TextRole::Meta.style(t, size))
            .color(ink)
            .wrap();
        let refresh = ButtonProps::new(
            format!("{}-refresh", self.key),
            FreshnessWords::Refresh.text(locale),
        )
        .kind(ButtonKind::Ghost)
        .size(ButtonSize::Small)
        .disabled(!self.can_refresh())
        .view::<S>(t, move |state| on_refresh(state));
        let mut badge = col().key(self.key.clone()).role("group").gap(s.xs);
        badge = if size.is_compact() {
            badge
                .child(line)
                .child(fit(size, refresh.min_h(size.hit_target(t))))
        } else {
            badge.child(
                row()
                    .gap(s.sm)
                    .center_y()
                    .child(col().grow(1.0).shrink().min_w(s.none).child(line))
                    .child(refresh),
            )
        };
        if let Some(reason) = self.reason {
            badge = badge.child(
                caption(t, size, reason)
                    .key(format!("{}-reason", self.key))
                    .color(t.kit.c.danger.fg)
                    .role("alert"),
            );
        }
        badge
    }
}
