//! The Compact segmented track.
//!
//! A few mutually exclusive choices side by side on one sunken track, each
//! a touch-height segment, the chosen one raised. It is the phone's form of
//! [`super::segmented`], whose kit control draws under a touch target; as a tab
//! list its segments are tabs, otherwise radios.

use crate::size_class::SizeClass;
use crate::theme::Tokens;
use crate::theme::rune::{El, Haptic, TextStyle, Tx, row, text};

#[derive(Debug, Clone, PartialEq, Eq)]
struct Segment {
    key: String,
    label: String,
    chosen: bool,
}

/// A Compact segmented track and what each segment is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SegmentTrack {
    key: String,
    label: String,
    tabs: bool,
    segments: Vec<Segment>,
}

impl SegmentTrack {
    #[must_use]
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            tabs: false,
            segments: Vec::new(),
        }
    }

    #[must_use]
    pub const fn tabs(mut self) -> Self {
        self.tabs = true;
        self
    }

    #[must_use]
    pub fn segment(
        mut self,
        key: impl Into<String>,
        label: impl Into<String>,
        chosen: bool,
    ) -> Self {
        self.segments.push(Segment {
            key: key.into(),
            label: label.into(),
            chosen,
        });
        self
    }

    // Why: Rune's haptic rides the press's transaction, so the pick takes
    // one; a segment already chosen is pressed without a tick.
    pub fn view<S: 'static>(
        self,
        t: &Tokens,
        on_pick: impl Fn(&mut S, usize, &mut Tx) + Clone + 'static,
    ) -> El {
        let s = &t.layout.space;
        let (group, part) = if self.tabs {
            ("tablist", "tab")
        } else {
            ("radiogroup", "radio")
        };
        let segments = self.segments.into_iter().enumerate().map(|(at, segment)| {
            let on_pick = on_pick.clone();
            let chosen = segment.chosen;
            drawn(t, segment, part).on_press_tx(move |state: &mut S, tx| {
                if !chosen {
                    tx.haptic(Haptic::Selection);
                }
                on_pick(state, at, tx);
            })
        });
        row()
            .key(self.key)
            .role(group)
            .label(self.label)
            .w_full()
            .padding(s.xxs)
            .gap(s.xxs)
            .radius(t.layout.control_radius)
            .fill(t.phone.pressed)
            .children(segments)
    }
}

fn drawn(t: &Tokens, segment: Segment, part: &'static str) -> El {
    let p = &t.phone;
    let font = if segment.chosen {
        TextStyle {
            weight: t.headings.title.weight,
            ..t.kit.ty.ui
        }
    } else {
        t.kit.ty.ui
    };
    let words = text(segment.label.clone())
        .font(font)
        .color(p.text)
        .truncate()
        .a11y_hidden();
    let mut el = row()
        .key(segment.key)
        .role(part)
        .label(segment.label)
        .checked(segment.chosen)
        .grow(1.0)
        .min_w(t.layout.space.none)
        .min_h(SizeClass::Compact.hit_target(t))
        .center()
        .radius(t.layout.control_radius)
        .focusable(true)
        .press_fill(p.raised)
        .child(words);
    if segment.chosen {
        el = el.fill(p.raised).border(t.layout.hairline, p.hairline);
    }
    crate::motion::pressable(t, crate::focus::ring(t, el))
}
