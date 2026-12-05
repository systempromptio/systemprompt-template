//! The graph's furniture: the zoom toolbar, the legend in the corner and
//! the count badge on a folded hub.

use super::draw::Scene;
use super::host::GraphIntent;
use super::strings::GraphWords;
use super::{EdgeStyle, GraphNode, GraphState, GraphView, LegendMark};
use crate::button::{ButtonKind, ButtonProps, ButtonSize};
use crate::chart::series_color;
use crate::icon_button::{IconButtonKind, IconButtonProps};
use crate::locale::{Catalogue, Plural, fill};
use crate::theme::Tokens;
use crate::theme::rune::{El, Icon, LineCap, Shape, canvas, col, el, row};
use crate::theme::rune_kit::glyphs::{FIT, MINUS, PLUS};
use crate::typography::caption;

const LEGEND_SPAN: f32 = 2.5;
const BESIDE_SHARE: f32 = 3.0;
const LEGEND_ROWS_BELOW: f32 = 1.0;
const BADGE_CORNER: f32 = std::f32::consts::FRAC_1_SQRT_2;
const BADGE_SPAN: f32 = 2.0;
const DASH_PIECES: f32 = 5.0;

fn sample(t: &Tokens, style: EdgeStyle, [long, tall]: [f32; 2]) -> Shape {
    let (none, mid) = (t.layout.space.none, tall / 2.0);
    let (width, ink) = (t.icons.stroke, t.kit.c.border_strong);
    match style {
        EdgeStyle::Solid => Shape::new().line([none, mid], [long, mid], width, LineCap::Round, ink),
        EdgeStyle::Dashed => {
            let piece = long / DASH_PIECES;
            [none, piece * 2.0, piece * 4.0]
                .into_iter()
                .fold(Shape::new(), |shape, from| {
                    shape.line([from, mid], [from + piece, mid], width, LineCap::Butt, ink)
                })
        },
    }
}

impl<S: 'static> GraphView<S> {
    const fn button_size(&self) -> ButtonSize {
        if self.class.is_compact() {
            ButtonSize::Medium
        } else {
            ButtonSize::Small
        }
    }

    pub(super) fn controls(&self, t: &Tokens, state: &GraphState) -> El {
        let space = &t.layout.space;
        let access = self.host.access;
        let size = self.button_size();
        let button =
            |name: &str, glyph: &'static Icon, word: GraphWords, act: fn(&mut GraphState)| {
                IconButtonProps::new(
                    format!("{}-{name}", self.key),
                    glyph,
                    word.text(self.locale),
                )
                .kind(IconButtonKind::Ghost)
                .size(size)
                .view(t, move |s: &mut S| act(access(s)))
            };
        let mut bar = row()
            .key(format!("{}-zoom", self.key))
            .role("toolbar")
            .label(GraphWords::Zoom.text(self.locale))
            .absolute(space.xs, space.xs)
            .gap(space.xxs)
            .radius(t.layout.control_radius)
            .fill(t.kit.c.surface_raised)
            .child(button(
                "zoom-in",
                &PLUS,
                GraphWords::ZoomIn,
                GraphState::zoom_in,
            ))
            .child(button(
                "zoom-out",
                &MINUS,
                GraphWords::ZoomOut,
                GraphState::zoom_out,
            ))
            .child(button(
                "zoom-reset",
                &FIT,
                GraphWords::Reset,
                GraphState::reset,
            ));
        if state.spotlight.is_some() {
            let host = self.host.clone();
            bar = bar.child(
                ButtonProps::new(
                    format!("{}-unfocus", self.key),
                    GraphWords::ClearFocus.text(self.locale),
                )
                .kind(ButtonKind::Ghost)
                .size(size)
                .view(t, move |s: &mut S| {
                    let graph = (host.access)(s);
                    graph.clear_focus();
                    graph.reset();
                    host.send(s, GraphIntent::ClearFocus);
                }),
            );
        }
        bar
    }

    pub(super) fn chrome_reach(&self, t: &Tokens) -> f32 {
        let space = &t.layout.space;
        let line = self.metrics(t).line.max(space.sm);
        let bar = t.layout.min_hit_target + space.xs;
        if self.extras.legend.is_empty() {
            return bar;
        }
        let rows = self.extras.legend.len() as f32;
        if self.legend_below(t) {
            let top = t.layout.min_hit_target + space.sm;
            top + LEGEND_ROWS_BELOW.mul_add(line, space.xs * 2.0)
        } else {
            let column = rows.mul_add(line, (rows - 1.0) * space.xxs);
            space.xs.mul_add(3.0, column).max(bar)
        }
    }

    fn legend_below(&self, t: &Tokens) -> bool {
        self.size[0] < t.layout.space.xxxl * LEGEND_SPAN * BESIDE_SHARE
    }

    pub(super) fn legend(&self, t: &Tokens) -> Option<El> {
        if self.extras.legend.is_empty() {
            return None;
        }
        let space = &t.layout.space;
        let width = space.xxxl * LEGEND_SPAN;
        let left = (self.size[0] - width - space.xs).max(space.none);
        let top = if self.legend_below(t) {
            t.layout.min_hit_target + space.sm
        } else {
            space.xs
        };
        let entries = self.extras.legend.iter().enumerate().map(|(i, entry)| {
            let label = [("label", entry.label.as_str())];
            let (swatch, name) = match entry.mark {
                LegendMark::Tone(tone) => (
                    el().size(space.sm, space.sm)
                        .radius(t.layout.radius_full)
                        .fill(series_color(t, usize::from(tone))),
                    fill(GraphWords::LegendTone.text(self.locale), &label),
                ),
                LegendMark::Edge(style) => {
                    let word = match style {
                        EdgeStyle::Solid => GraphWords::LegendSolid,
                        EdgeStyle::Dashed => GraphWords::LegendDashed,
                    };
                    (
                        canvas(sample(t, style, [space.md, space.sm])).size(space.md, space.sm),
                        fill(word.text(self.locale), &label),
                    )
                },
            };
            row()
                .key(format!("{}-legend-{i}", self.key))
                .role("listitem")
                .label(name)
                .gap(space.xs)
                .center_y()
                .child(swatch.a11y_hidden())
                .child(
                    caption(t, self.class, entry.label.clone())
                        .truncate()
                        .a11y_hidden(),
                )
        });
        let below = self.legend_below(t);
        let (left, width) = if below {
            (
                space.xs,
                space.xs.mul_add(-2.0, self.size[0]).max(space.none),
            )
        } else {
            (left, width)
        };
        let frame = if below {
            row().flex_wrap().gap(space.sm)
        } else {
            col().gap(space.xxs)
        };
        Some(
            frame
                .key(format!("{}-legend", self.key))
                .role("list")
                .label(GraphWords::Legend.text(self.locale))
                .absolute(left, top)
                .w(width)
                .px(space.xs)
                .py(space.xs)
                .radius(t.layout.control_radius)
                .fill(t.kit.c.surface_raised)
                .children(entries),
        )
    }

    pub(super) fn badge(
        &self,
        t: &Tokens,
        node: &GraphNode,
        scene: &Scene<'_>,
        hidden: usize,
    ) -> Option<El> {
        if hidden == 0 {
            return None;
        }
        let &(at, radius) = scene.at.get(node.id.as_str())?;
        let space = &t.layout.space;
        let side = space.lg;
        let [w, h] = self.size;
        let corner = radius * BADGE_CORNER;
        let left = (at[0] + corner - side / 2.0)
            .clamp(space.none, side.mul_add(-BADGE_SPAN, w).max(space.none));
        let top = (at[1] - corner - side / 2.0).clamp(space.none, (h - side).max(space.none));
        let count = hidden.to_string();
        let name = Plural::new(GraphWords::ExpandOne, GraphWords::ExpandOther).say(
            self.locale,
            hidden as u64,
            &[],
        );
        let host = self.host.clone();
        let id = node.id.clone();
        Some(
            row()
                .key(format!("{}-badge-{}", self.key, node.id))
                .role("button")
                .label(name)
                .focusable(true)
                .press_on_return()
                .absolute(left, top)
                .h(side)
                .px(space.xxs)
                .center_y()
                .radius(t.layout.radius_full)
                .fill(t.kit.c.surface_raised)
                .border(t.layout.hairline, t.kit.c.border_strong)
                .opacity(scene.opacity(&node.id))
                .on_press(move |s: &mut S| {
                    (host.access)(s).expand(&id);
                    host.send(s, GraphIntent::Expand(id.clone()));
                })
                .child(
                    caption(
                        t,
                        self.class,
                        fill(GraphWords::Badge.text(self.locale), &[("count", &count)]),
                    )
                    .a11y_hidden(),
                ),
        )
    }
}
