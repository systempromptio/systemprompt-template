//! Spinners, progress bars, status dots and skeletons.

use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::indicators::{ProgressBar, Spinner, StatusDot};
use systemprompt_ui_components::skeleton::Skeleton;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::El;

use crate::story::{Story, page};

fn dot(t: &Tokens, tone: Tone) -> El {
    page(t, StatusDot::new("status", tone, "Connected").build(t))
}

pub(super) const STORIES: &[Story] = &[
    story!(
        "spinner/default",
        "Spinner",
        "spinner",
        "A labelled spinner that readers hear as busy.",
        |t, _| page(
            t,
            Spinner::new()
                .label("Loading sessions")
                .build(t)
                .key("spinner")
        )
    ),
    story!(
        "spinner/accent",
        "Spinner, accent",
        "spinner",
        "The accent spinner.",
        |t, _| page(
            t,
            Spinner::new()
                .label("Loading sessions")
                .accent()
                .build(t)
                .key("spinner")
        )
    ),
    story!(
        "progress-bar/fraction",
        "Progress bar",
        "upload",
        "A progress bar a quarter of the way, with its label.",
        |t, _| page(
            t,
            ProgressBar::new("upload")
                .fraction(0.25)
                .label("Uploading")
                .build(t)
        )
    ),
    story!(
        "progress-bar/indeterminate",
        "Progress bar, indeterminate",
        "pending",
        "A progress bar with no known fraction.",
        |t, _| page(t, ProgressBar::new("pending").label("Waiting").build(t))
    ),
    story!(
        "status-dot/neutral",
        "Status dot, neutral",
        "status",
        "A status dot names its status in words.",
        |t, _| dot(t, Tone::Neutral)
    ),
    story!(
        "status-dot/accent",
        "Status dot, accent",
        "status",
        "An accent status dot.",
        |t, _| dot(t, Tone::Accent)
    ),
    story!(
        "status-dot/info",
        "Status dot, info",
        "status",
        "An info status dot.",
        |t, _| dot(t, Tone::Info)
    ),
    story!(
        "status-dot/success",
        "Status dot, success",
        "status",
        "A success status dot.",
        |t, _| dot(t, Tone::Success)
    ),
    story!(
        "status-dot/warning",
        "Status dot, warning",
        "status",
        "A warning status dot.",
        |t, _| dot(t, Tone::Warning)
    ),
    story!(
        "status-dot/danger",
        "Status dot, danger",
        "status",
        "A danger status dot.",
        |t, _| dot(t, Tone::Danger)
    ),
    story!(
        "status-dot/pulse",
        "Status dot, pulse",
        "syncing",
        "A pulsing status dot for work in progress.",
        |t, _| page(
            t,
            StatusDot::new("syncing", Tone::Info, "Syncing")
                .pulse(true)
                .build(t)
        )
    ),
    story!(
        "skeleton/default",
        "Skeleton",
        "loading",
        "A three-line skeleton that readers hear as one busy, labelled region.",
        |t, _| page(
            t,
            Skeleton::new("loading", "Loading sessions")
                .lines(3)
                .build(t)
        )
    ),
];
