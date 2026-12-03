//! Tabs, segmented controls and progress bars in a narrow pane: five long
//! translated labels inside 320pt, the compact strip, the captioned bar.

use systemprompt_ui_components::indicators::ProgressBar;
use systemprompt_ui_components::tabs::TabsProps;
use systemprompt_ui_components::tabs::segmented::SegmentedProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, el};

use crate::story::{Gallery, Story, page};

// Why: the narrowest pane a page-owning session lays a tab strip in.
const PANE: f32 = 320.0;

const SECTIONS: &[&str] = &[
    "Vue d'ensemble",
    "Connaissances",
    "Graphe des relations",
    "Activité récente",
    "Révision en attente",
];

fn labels(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_owned()).collect()
}

fn pane(t: &Tokens, content: El) -> El {
    page(t, col().w(PANE).gap(t.layout.space.sm).child(content))
}

fn sections() -> TabsProps {
    TabsProps::new("sections", "Sections", labels(SECTIONS))
        .selected(SECTIONS.len() - 1)
        .panel("panel")
}

fn tabs(t: &Tokens, props: &TabsProps) -> El {
    pane(
        t,
        col()
            .gap(t.layout.space.sm)
            .child(props.view(t, |_: &mut Gallery, _| {}))
            .child(
                el().key("panel")
                    .role("tabpanel")
                    .label("Révision en attente"),
            ),
    )
}

pub(super) const STORIES: &[Story] = &[
    story!(
        "tabs/pane-narrow",
        "Tabs, narrow pane",
        "sections",
        "Five long translated tabs share a 320pt pane, labels truncated, the last one selected.",
        |t, _| tabs(t, &sections())
    ),
    story!(
        "tabs/compact",
        "Tabs, compact",
        "sections",
        "The compact tab strip for a pane header, in a 320pt pane.",
        |t, _| tabs(t, &sections().compact())
    ),
    story!(
        "segmented/pane-narrow",
        "Segmented, narrow pane",
        "layout",
        "Five long translated options share a 320pt pane, the third chosen.",
        |t, _| pane(
            t,
            SegmentedProps::new("layout", "Disposition", labels(SECTIONS))
                .selected(Some(2))
                .compact()
                .view(t, |_: &mut Gallery, _| {})
        )
    ),
    story!(
        "progress-bar/caption",
        "Progress bar, captioned",
        "upload",
        "A progress bar that draws its label as a caption above the track.",
        |t, _| pane(
            t,
            ProgressBar::new("upload")
                .fraction(0.6)
                .label("Uploading")
                .caption()
                .build(t)
        )
    ),
];
