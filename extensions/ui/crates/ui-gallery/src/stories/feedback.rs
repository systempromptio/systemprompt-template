//! Banners, badges, spinners, progress bars, status dots and skeletons.

use systemprompt_ui_components::badge::Badge;
use systemprompt_ui_components::feedback::{Banner, Tone};
use systemprompt_ui_components::indicators::{ProgressBar, Spinner, StatusDot};
use systemprompt_ui_components::skeleton::Skeleton;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, row};

use crate::story::{Story, ignore, page};

fn banner(t: &Tokens, tone: Tone) -> El {
    page(
        t,
        Banner::new("banner", tone, "Sync resumes when you are online.").build(t),
    )
}

fn failed() -> Banner {
    Banner::new("banner", Tone::Danger, "The instance refused the token.")
}

fn badge(t: &Tokens, badge: Badge) -> El {
    page(t, row().child(badge.build(t).key("badge")))
}

fn dot(t: &Tokens, tone: Tone) -> El {
    page(t, StatusDot::new("status", tone, "Connected").build(t))
}

pub const STORIES: &[Story] = &[
    story!(
        "banner/neutral",
        "Banner, neutral",
        "banner",
        "A neutral banner: a message readers reach as a status.",
        |t, _| banner(t, Tone::Neutral)
    ),
    story!(
        "banner/accent",
        "Banner, accent",
        "banner",
        "An accent banner.",
        |t, _| banner(t, Tone::Accent)
    ),
    story!(
        "banner/info",
        "Banner, info",
        "banner",
        "An info banner.",
        |t, _| banner(t, Tone::Info)
    ),
    story!(
        "banner/success",
        "Banner, success",
        "banner",
        "A success banner.",
        |t, _| banner(t, Tone::Success)
    ),
    story!(
        "banner/warning",
        "Banner, warning",
        "banner",
        "A warning banner.",
        |t, _| banner(t, Tone::Warning)
    ),
    story!(
        "banner/danger",
        "Banner, danger",
        "banner",
        "A danger banner.",
        |t, _| banner(t, Tone::Danger)
    ),
    story!(
        "banner/title",
        "Banner, title",
        "banner",
        "A banner with a title above its message.",
        |t, _| page(t, failed().title("Sign-in failed").build(t))
    ),
    story!(
        "banner/action",
        "Banner, action",
        "banner",
        "A banner with one action button, the only Tab stop.",
        |t, _| page(
            t,
            failed()
                .title("Sign-in failed")
                .action("Retry", ignore)
                .build(t)
        )
    ),
    story!(
        "banner/dismissible",
        "Banner, dismissible",
        "banner",
        "A banner with an action and a dismiss button, in that Tab order.",
        |t, _| page(
            t,
            failed()
                .action("Retry", ignore)
                .dismiss("Dismiss", ignore)
                .build(t)
        )
    ),
    story!(
        "badge/neutral",
        "Badge, neutral",
        "badge",
        "A neutral badge: a short label.",
        |t, _| badge(t, Badge::new("Draft").tone(Tone::Neutral))
    ),
    story!(
        "badge/accent",
        "Badge, accent",
        "badge",
        "An accent badge.",
        |t, _| badge(t, Badge::new("New").tone(Tone::Accent))
    ),
    story!(
        "badge/info",
        "Badge, info",
        "badge",
        "An info badge.",
        |t, _| badge(t, Badge::new("Beta").tone(Tone::Info))
    ),
    story!(
        "badge/success",
        "Badge, success",
        "badge",
        "A success badge.",
        |t, _| badge(t, Badge::new("Passed").tone(Tone::Success))
    ),
    story!(
        "badge/warning",
        "Badge, warning",
        "badge",
        "A warning badge.",
        |t, _| badge(t, Badge::new("Expiring").tone(Tone::Warning))
    ),
    story!(
        "badge/danger",
        "Badge, danger",
        "badge",
        "A danger badge.",
        |t, _| badge(t, Badge::new("Failed").tone(Tone::Danger))
    ),
    story!(
        "badge/pill",
        "Badge, pill",
        "badge",
        "The pill shape.",
        |t, _| badge(t, Badge::new("12").tone(Tone::Accent).pill())
    ),
    story!(
        "badge/solid",
        "Badge, solid",
        "badge",
        "The solid fill.",
        |t, _| badge(t, Badge::new("Live").tone(Tone::Danger).solid())
    ),
    story!(
        "badge/icon",
        "Badge, icon",
        "badge",
        "A badge with a leading glyph; the label still names it.",
        |t, _| badge(
            t,
            Badge::new("Verified")
                .tone(Tone::Success)
                .icon(t.kit.glyph.check)
        )
    ),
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
