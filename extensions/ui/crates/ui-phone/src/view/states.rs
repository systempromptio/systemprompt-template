//! What every list and detail shares.
//!
//! The scrolling page on the one canvas, and its phase drawn the same way
//! everywhere: a skeleton card with the rows' geometry, an empty list as its
//! glyph over what it is and what fills it, stale content with when and why, an
//! error or offline state with a retry.

use systemprompt_ui_components::empty_state::EmptyState;
use systemprompt_ui_components::grouped::{self, GroupedCard};
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::notice::{Callout, CalloutTone, InlineNotice};
use systemprompt_ui_components::scroll::ScrollArea;
use systemprompt_ui_components::theme::rune::{El, Icon, TextStyle, col, el, row, text};

use super::Ctx;
use super::words::ShellWords as W;
use crate::clock::relative;
use crate::model::ListPhase;
use crate::route::Screen;
use crate::state::{Intent, PhoneState};

// Why: Enough skeleton rows to fill a phone's first screen of rows.
const SKELETON_ROWS: usize = 6;

pub(super) struct Empty {
    pub glyph: &'static Icon,
    pub what: &'static str,
    pub title: &'static str,
    pub next: &'static str,
    pub leading: Option<f32>,
}

fn scroll(c: &Ctx<'_>, s: &PhoneState, (key, label): (&str, &str), children: Vec<El>) -> El {
    let sp = &c.t.layout.space;
    let inset = if c.size.is_compact() { sp.md } else { sp.xl };
    let body = col()
        .key("body")
        .w_full()
        .px(inset)
        .pt(sp.sm)
        .pb(c.insets.lift() + sp.lg)
        .gap(sp.md)
        .children(children);
    super::scrolled_under(
        ScrollArea::new(key)
            .label(label)
            .child(body)
            .build(c.t)
            .fill(c.t.phone.canvas),
        s,
    )
}

// Why: every page is drawn on the one canvas; what stands on it (a card, a
// bubble, a sheet) is raised from it.
pub(super) fn scroll_page(
    c: &Ctx<'_>,
    s: &PhoneState,
    key: &str,
    label: &str,
    children: Vec<El>,
) -> El {
    scroll(c, s, (key, label), children)
}

fn retry(screen: &Screen) -> impl Fn(&mut PhoneState) + 'static {
    let screen = screen.clone();
    move |s: &mut PhoneState| s.send(Intent::Refresh(screen.clone()))
}

fn line(c: &Ctx<'_>, key: &str, font: TextStyle, share: f32) -> El {
    let fill = c.t.phone.pressed;
    row()
        .key(key.to_owned())
        .w_full()
        .h(font.line_height)
        .center_y()
        .child(
            el().h(font.size)
                .radius(c.t.kit.radius.xs)
                .fill(fill)
                .grow(share),
        )
        .child(el().grow(1.0))
}

const TITLE_SHARE: f32 = 2.0;
const SUBTITLE_SHARE: f32 = 0.5;

pub(super) fn skeleton_row(c: &Ctx<'_>, key: String, leading: Option<f32>) -> El {
    let t = c.t;
    let mut root = grouped::frame(t, key).a11y_hidden();
    if let Some(side) = leading {
        root = root.child(
            el().size(side, side)
                .radius(t.layout.control_radius)
                .fill(t.phone.pressed),
        );
    }
    root.child(
        col()
            .key("copy")
            .grow(1.0)
            .shrink()
            .min_w(t.layout.space.none)
            .child(line(c, "title", t.kit.ty.body, TITLE_SHARE))
            .child(line(c, "subtitle", t.kit.ty.text_small, SUBTITLE_SHARE)),
    )
}

pub(super) fn empty_line(c: &Ctx<'_>, empty: &Empty) -> El {
    let words = format!("{} {}", empty.title, empty.next);
    text(words.clone())
        .key("empty")
        .role("status")
        .label(words)
        .font(c.t.kit.ty.ui)
        .color(c.t.phone.text_tertiary)
        .wrap()
        .w_full()
        .px(c.t.layout.space.md)
}

fn phased(
    c: &Ctx<'_>,
    phase: &ListPhase,
    empty: &Empty,
    screen: &Screen,
    content: impl FnOnce() -> Vec<El>,
) -> Vec<El> {
    let what = empty.what;
    let leading = empty.leading;
    match phase {
        ListPhase::Loading => vec![
            col()
                .key("skeleton")
                .label(W::LoadingWhat.say(c.locale, &[("what", what)]))
                .busy(true)
                .w_full()
                .child(
                    GroupedCard::new("skeleton-card", grouped::inset(c.t, leading))
                        .rows(
                            (0..SKELETON_ROWS)
                                .map(|i| skeleton_row(c, format!("row-{i}"), leading)),
                        )
                        .build(c.t),
                ),
        ],
        ListPhase::Empty => vec![
            EmptyState::new("empty", empty.next)
                .headed(empty.glyph, empty.title)
                .build(c.t),
        ],
        ListPhase::Error { cause, offline } => {
            let (tone, title) = if *offline {
                (CalloutTone::Warning, W::YouAreOffline)
            } else {
                (CalloutTone::Danger, W::CouldNotLoad)
            };
            let key = if *offline { "offline" } else { "error" };
            vec![
                Callout::new(key, tone, title.text(c.locale), cause.clone())
                    .size_class(c.size)
                    .action(W::TryAgain.text(c.locale), retry(screen))
                    .build(c.t),
            ]
        },
        ListPhase::Stale { since, why } => {
            let mut out = vec![
                InlineNotice::new(
                    "stale",
                    W::ShownFrom.say(
                        c.locale,
                        &[("when", &relative(c.now, *since)), ("why", why)],
                    ),
                )
                .size_class(c.size)
                .action(W::Refresh.text(c.locale), retry(screen))
                .build(c.t),
            ];
            out.extend(content());
            out
        },
        ListPhase::Content | ListPhase::Waiting => content(),
    }
}

pub(super) fn carded(
    c: &Ctx<'_>,
    phase: &ListPhase,
    rows: Vec<El>,
    empty: &Empty,
    screen: &Screen,
) -> Vec<El> {
    let leading = empty.leading;
    phased(c, phase, empty, screen, || {
        if rows.is_empty() {
            Vec::new()
        } else {
            vec![
                GroupedCard::new("rows", grouped::inset(c.t, leading))
                    .rows(rows)
                    .build(c.t),
            ]
        }
    })
}
