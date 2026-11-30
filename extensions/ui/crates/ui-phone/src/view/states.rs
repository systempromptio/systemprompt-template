//! What every list and detail shares: the scrolling page, and its phase
//! drawn the same way everywhere (a skeleton with the rows' geometry, an
//! empty state with the next action, stale content with when and why, an
//! error or offline state with a retry).

use systemprompt_ui_components::empty_state::EmptyState;
use systemprompt_ui_components::notice::{Callout, CalloutTone, InlineNotice};
use systemprompt_ui_components::scroll::ScrollArea;
use systemprompt_ui_components::skeleton::{RowKind, skeleton_row};
use systemprompt_ui_components::theme::rune::{El, col};

use super::Ctx;
use crate::clock::relative;
use crate::model::ListPhase;
use crate::route::Screen;
use crate::state::{Intent, PhoneState};

// Why: enough skeleton rows to fill a phone's first screen of tall rows.
const SKELETON_ROWS: usize = 6;

/// An empty state's words.
pub struct Empty {
    /// What the list holds, for the skeleton's label ("approvals").
    pub what: &'static str,
    pub title: &'static str,
    pub next: &'static str,
}

/// A scrolling page of `children` with the page's inset.
pub fn page(c: &Ctx<'_>, key: &str, label: &str, children: Vec<El>) -> El {
    let sp = &c.t.layout.space;
    let inset = if c.size.is_compact() { sp.md } else { sp.xl };
    let body = col()
        .key("body")
        .w_full()
        .px(inset)
        .pt(sp.sm)
        .pb(c.insets.lift() + sp.lg)
        .gap(sp.sm)
        .children(children);
    ScrollArea::new(key).label(label).child(body).build(c.t)
}

fn retry(screen: &Screen) -> impl Fn(&mut PhoneState) + 'static {
    let screen = screen.clone();
    move |s: &mut PhoneState| s.send(Intent::Refresh(screen.clone()))
}

// Why: the kit's skeleton list draws its rows at the kit's tall row height,
// which is under the 44 pt touch target at Compact; the rows here take the
// size class's hit target as their floor, so the skeleton is built the same
// way to keep the loaded rows' geometry (X15).

/// The list's phase around its rows.
pub fn listed(
    c: &Ctx<'_>,
    phase: &ListPhase,
    rows: Vec<El>,
    empty: &Empty,
    screen: &Screen,
) -> Vec<El> {
    let what = empty.what;
    match phase {
        ListPhase::Loading => vec![
            col()
                .key("skeleton")
                .label(format!("Loading {what}"))
                .busy(true)
                .w_full()
                .children((0..SKELETON_ROWS).map(|i| {
                    skeleton_row(c.t, format!("row-{i}"), RowKind::Tall, None)
                        .min_h(c.size.hit_target(c.t))
                })),
        ],
        ListPhase::Empty => vec![
            EmptyState::new("empty", empty.title)
                .description(empty.next)
                .build(c.t),
        ],
        ListPhase::Error { cause, offline } => {
            let (tone, title) = if *offline {
                (CalloutTone::Warning, "You are offline")
            } else {
                (CalloutTone::Danger, "This could not load")
            };
            let key = if *offline { "offline" } else { "error" };
            vec![
                Callout::new(key, tone, title, cause.clone())
                    .size_class(c.size)
                    .action("Try again", retry(screen))
                    .build(c.t),
            ]
        },
        ListPhase::Stale { since, why } => {
            let mut out = vec![
                InlineNotice::new(
                    "stale",
                    format!("Shown from {}. {why}", relative(c.now, *since)),
                )
                .size_class(c.size)
                .action("Refresh", retry(screen))
                .build(c.t),
            ];
            out.extend(rows);
            out
        },
        ListPhase::Content | ListPhase::Waiting => rows,
    }
}
