// The sidebar foot's fit: its parts fold in order as the width shrinks, the
// list above it fades over a layout token, and the release track's tag is
// never doubled in the window title.

use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::frame::channel::{Preview, ReleaseTrack, status_preview, titled};
use systemprompt_ui_views::frame::status_pill::{
    FootFit, FootWidths, PillFit, fit_foot, foot_fade,
};

use crate::views_support::{BRAND, tokens};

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
