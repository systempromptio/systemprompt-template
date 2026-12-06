// The sidebar foot's fit: its parts fold in order as the width shrinks, the
// list above it fades over a layout token, and the release track's tag is
// never doubled in the window title.

use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::theme::rune::{Cx, El, col, row};
use systemprompt_ui_views::frame::channel::{
    Preview, PreviewStep, ReleaseTrack, preview_next, preview_words, status_preview, titled,
};
use systemprompt_ui_views::frame::status_pill::{
    FootFit, FootWidths, PillFit, PillInputs, PillKind, PillTone, UpdateItem, fit_foot, foot_fade,
    status_pill,
};
use systemprompt_ui_views::frame::{
    CHANNEL_TAG_KEY, FOOT_STATUS_KEY, FootStatus, FrameIntent, ListExtras, SidebarParts, SizeClass,
    sidebar_layered_status,
};

use crate::common::{Host, status};
use crate::views_support::{BRAND, REGULAR, run, tokens};

const WIDTHS: FootWidths = FootWidths {
    wordmark: 80.0,
    channel: 40.0,
    pill: 100.0,
    compact: 60.0,
    icon: 20.0,
    gap: 8.0,
};

#[test]
fn sidebar_foot_folds_wordmark_then_channel_then_pill() {
    let fit = |w| fit_foot(w, &WIDTHS);
    let full = FootFit {
        wordmark: true,
        channel: true,
        pill: PillFit::Full,
    };
    assert_eq!(fit(500.0), full);
    assert_eq!(fit(236.0), full);
    assert_eq!(
        fit(235.0),
        FootFit {
            wordmark: false,
            ..full
        }
    );
    assert_eq!(
        fit(148.0),
        FootFit {
            wordmark: false,
            ..full
        }
    );
    assert_eq!(
        fit(147.0),
        FootFit {
            wordmark: false,
            channel: false,
            pill: PillFit::Full
        }
    );
    assert_eq!(fit(99.0).pill, PillFit::Compact);
    assert_eq!(fit(59.0).pill, PillFit::Icon);
    let mut last = 0;
    for w in (0..=500).rev().step_by(5) {
        let f = fit(f32::from(u16::try_from(w).unwrap_or_default()));
        let rank = usize::from(!f.wordmark)
            + usize::from(!f.channel)
            + match f.pill {
                PillFit::Full => 0,
                PillFit::Compact => 1,
                PillFit::Icon => 2,
            };
        assert!(rank >= last, "nothing comes back as the width shrinks");
        last = rank;
    }
}

#[test]
fn sidebar_foot_a_missing_channel_takes_no_room() {
    let release = FootWidths {
        channel: 0.0,
        ..WIDTHS
    };
    assert!(!fit_foot(187.0, &release).wordmark);
    assert!(fit_foot(188.0, &release).wordmark);
}

#[test]
fn sidebar_foot_fades_over_a_layout_token() {
    let t = tokens(BRAND, false);
    assert!(foot_fade(t) > 0.0);
    assert!((foot_fade(t) - t.layout.space.xl).abs() < f32::EPSILON);
}

#[test]
fn sidebar_foot_channel_tag_is_never_doubled() {
    for locale in [Locale::En, Locale::Es, Locale::Fr, Locale::Nl] {
        assert_eq!(titled("Chat", ReleaseTrack::Release, locale), "Chat");
        for track in [ReleaseTrack::Canary, ReleaseTrack::Dev] {
            let once = titled("Chat", track, locale);
            assert!(once.starts_with('[') && once.ends_with("] Chat"), "{once}");
            assert_eq!(titled(&once, track, locale), once);
        }
    }
}

#[test]
fn sidebar_foot_simulator_is_withheld_in_release() {
    assert!(matches!(
        status_preview(ReleaseTrack::Release, 0, Locale::En),
        Preview::Withheld(_)
    ));
    let kinds: Vec<_> = (0..5)
        .map(
            |i| match status_preview(ReleaseTrack::Canary, i, Locale::En) {
                Preview::Step(pill) => pill.map(|p| p.kind),
                Preview::Withheld(_) => panic!("canary cycles"),
            },
        )
        .collect();
    assert_eq!(kinds.iter().flatten().count(), 4);
}

struct FootHost {
    host: Host,
    foot: FootStatus<Self>,
    pressed: usize,
}

fn apply(s: &mut FootHost, intent: FrameIntent) {
    s.host.intents.push(intent);
}

fn pressed(s: &mut FootHost) {
    s.pressed += 1;
}

fn foot_view(s: &FootHost, _: &mut Cx<FootHost>) -> El {
    let h = &s.host;
    let parts = SidebarParts {
        destinations: &h.destinations,
        search: None,
        filter: None,
        status: status(h),
        signed_in: h.signed_in,
        open: true,
        failed: None,
    };
    let mut layer = Vec::new();
    let drawn = sidebar_layered_status(
        h.tokens(),
        (&h.sidebar_model(), parts),
        &ListExtras::default(),
        (SizeClass::Regular, apply),
        (&mut layer, &s.foot),
    );
    row()
        .w_full()
        .h_full()
        .child(col().w(s.foot.width).h_full().child(drawn))
}

fn keys(foot: FootStatus<FootHost>) -> Vec<String> {
    let state = FootHost {
        host: Host::new(BRAND, false),
        foot,
        pressed: 0,
    };
    let rt = run(state, foot_view, REGULAR, false);
    rt.elements()
        .into_iter()
        .filter(|e| !e.exiting)
        .filter_map(|e| e.key)
        .collect()
}

fn install() -> PillInputs<'static> {
    PillInputs {
        update: Some(UpdateItem::Staged {
            busy: false,
            runnable: true,
        }),
        ..PillInputs::default()
    }
}

#[test]
fn sidebar_foot_draws_the_pill_and_the_channel_tag_at_a_wide_column() {
    let foot = FootStatus {
        pill: status_pill(&install(), Locale::En),
        track: ReleaseTrack::Canary,
        width: 320.0,
        press: Some(pressed),
    };
    let drawn = keys(foot);
    for key in [FOOT_STATUS_KEY, CHANNEL_TAG_KEY, "status-pill"] {
        assert!(drawn.iter().any(|k| k == key), "{key} is drawn");
    }
}

#[test]
fn sidebar_foot_folds_the_channel_tag_first_at_a_narrow_column() {
    let foot = FootStatus {
        pill: status_pill(&install(), Locale::En),
        track: ReleaseTrack::Canary,
        width: 120.0,
        press: None,
    };
    let drawn = keys(foot);
    assert!(drawn.iter().any(|k| k == "status-pill"));
    assert!(!drawn.iter().any(|k| k == CHANNEL_TAG_KEY));
}

#[test]
fn sidebar_foot_release_draws_no_tag_and_quiet_draws_no_line() {
    let account = PillInputs {
        account: Some((PillTone::Danger, "Sign in again")),
        ..PillInputs::default()
    };
    let foot = FootStatus {
        pill: status_pill(&account, Locale::En),
        track: ReleaseTrack::Release,
        width: 320.0,
        press: None,
    };
    let drawn = keys(foot);
    assert!(drawn.iter().any(|k| k == "status-pill"));
    assert!(!drawn.iter().any(|k| k == CHANNEL_TAG_KEY));
    let quiet = FootStatus {
        pill: None,
        track: ReleaseTrack::Release,
        width: 320.0,
        press: None,
    };
    assert!(!keys(quiet).iter().any(|k| k == FOOT_STATUS_KEY));
}

#[test]
fn sidebar_foot_preview_walks_every_state_then_ends() {
    let mut at = None;
    let mut kinds = Vec::new();
    loop {
        match preview_next(ReleaseTrack::Dev, at, Locale::En) {
            PreviewStep::Show(n) => {
                at = Some(n);
                if let Preview::Step(pill) = status_preview(ReleaseTrack::Dev, n, Locale::En) {
                    kinds.push(pill.map(|p| p.kind));
                }
            },
            PreviewStep::Done => break,
            PreviewStep::Withheld(_) => panic!("dev has the simulator"),
        }
    }
    assert_eq!(kinds.first(), Some(&Some(PillKind::Account)));
    assert_eq!(kinds.last(), Some(&None));
    assert!(matches!(
        preview_next(ReleaseTrack::Release, None, Locale::En),
        PreviewStep::Withheld(_)
    ));
    assert_eq!(ReleaseTrack::from_key("internal"), ReleaseTrack::Release);
    assert_eq!(ReleaseTrack::from_key("canary"), ReleaseTrack::Canary);
}

#[test]
fn sidebar_foot_preview_words_in_every_language() {
    for locale in [Locale::En, Locale::Es, Locale::Fr, Locale::Nl] {
        let words: Vec<String> = (0..5)
            .map(|n| preview_words(Some(n), locale))
            .chain([preview_words(None, locale)])
            .collect();
        assert!(words.iter().all(|w| !w.is_empty() && !w.contains('{')));
        let distinct: std::collections::HashSet<_> = words.iter().collect();
        assert_eq!(distinct.len(), words.len(), "{locale:?}");
    }
}
