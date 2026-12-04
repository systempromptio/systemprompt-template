//! The strip the tab list and the segmented control draw: segments each as
//! wide as their own label, never cut, on a quiet track that scrolls
//! sideways when the labels outgrow the pane; the chosen segment carries the
//! one selection treatment (the shared selection tint, the accent ink and the
//! medium weight) and a press brings it into view.

use systemprompt_ui_theme::Tokens;
use systemprompt_ui_theme::rune::{El, Orientation, Tx, row, text};
use systemprompt_ui_theme::rune_kit::{SegmentedMetrics, State};

use super::fit;
use crate::size_class::SizeClass;

pub(crate) struct Strip<'a> {
    pub key: &'a str,
    pub label: &'a str,
    pub labels: &'a [String],
    pub keys: &'a [String],
    pub selected: Option<usize>,
    pub shown: &'a [(usize, State)],
    pub tabs: bool,
    pub controls: Option<&'a str>,
    pub compact: bool,
    pub touch: bool,
}

pub(crate) fn segment_key(keys: &[String], index: usize) -> String {
    keys.get(index)
        .cloned()
        .unwrap_or_else(|| format!("segment{index}"))
}

impl Strip<'_> {
    pub(crate) fn build<S: 'static>(
        &self,
        t: &Tokens,
        on_select: impl Fn(&mut S, usize) + Clone + 'static,
    ) -> El {
        let kit = fit::kit(t, self.compact);
        let m = kit
            .metrics
            .segmented
            .unwrap_or_else(|| SegmentedMetrics::kit(&kit));
        let n = self.labels.len().max(1);
        let m = self.sized(t, m);
        let mut track = row()
            .key(self.key.to_owned())
            .role(if self.tabs { "tablist" } else { "radiogroup" })
            .label(self.label.to_owned())
            .focus_group()
            .h(m.height)
            .center_y()
            .radius(t.layout.control_radius)
            .fill(t.kit.c.layer_01)
            .padding(m.inset)
            .gap(m.gap);
        if self.tabs {
            track = track.orientation(Orientation::Horizontal);
        }
        let segments = self
            .labels
            .iter()
            .enumerate()
            .map(|(i, words)| self.segment(t, (m, n), (i, words), on_select.clone()));
        // Why: the viewport takes the pane's width and its content keeps the
        // labels' natural width, so a strip that does not fit scrolls rather
        // than cutting a label; one that fits keeps its own size.
        row()
            .key(format!("{}-scroll", self.key))
            .shrink()
            .min_w(t.layout.space.none)
            .scroll_x()
            .scroll_edge_fade(t.layout.space.md)
            .child(track.children(segments))
    }

    // Why: the track grows around segments that are a touch target tall.
    fn sized(&self, t: &Tokens, m: SegmentedMetrics) -> SegmentedMetrics {
        if !self.touch {
            return m;
        }
        let hit = SizeClass::Compact.hit_target(t) + m.inset + m.inset;
        SegmentedMetrics {
            height: m.height.max(hit),
            ..m
        }
    }

    fn segment<S: 'static>(
        &self,
        t: &Tokens,
        (metrics, count): (SegmentedMetrics, usize),
        (i, words): (usize, &String),
        on_select: impl Fn(&mut S, usize) + Clone + 'static,
    ) -> El {
        let k = &t.kit;
        let st = self
            .shown
            .iter()
            .rev()
            .find(|(at, _)| *at == i)
            .map_or(State::Rest, |(_, s)| *s);
        let on = self.selected == Some(i);
        let off = st == State::Disabled;
        let (ink, font) = if off {
            (t.colors.text_disabled, k.ty.ui)
        } else if on {
            (k.c.text_accent, k.ty.ui_medium)
        } else {
            (k.c.text_muted, k.ty.ui)
        };
        let key = segment_key(self.keys, i);
        let mut seg = row()
            .key(key.clone())
            .role(if self.tabs { "tab" } else { "radio" })
            .label(words.clone())
            .focusable(!off)
            .focus_selected(on)
            .disabled(off)
            .position_in_set(i + 1, count)
            .h(metrics.height - metrics.inset - metrics.inset)
            .px(metrics.padding_x)
            .center()
            .radius((t.layout.control_radius - metrics.inset).max(t.layout.space.none))
            .child(
                text(words.clone())
                    .key("label")
                    .font(font)
                    .color(ink)
                    .a11y_hidden(),
            );
        if on && let Some(panel) = self.controls {
            seg = seg.controls(panel.to_owned());
        }
        if on {
            seg = seg.fill(t.colors.interaction_selected);
        } else if st == State::Hover {
            seg = seg.fill(k.c.hover);
        } else if !off {
            seg = k.interactive(seg);
        }
        if off {
            return seg;
        }
        let scope = format!("{}-scroll", self.key);
        let seg = crate::focus::ring(t, seg);
        crate::motion::pressable(t, seg).on_press_tx(move |s: &mut S, tx: &mut Tx| {
            tx.scroll_into_view_in(scope.clone(), key.clone());
            on_select(s, i);
        })
    }
}
