use systemprompt_ui_components::badge::Badge;
use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::theme::rune::{Cx, El, row};

use crate::{field, has, node, runtime_in, tokens};

const TONES: [Tone; 6] = [
    Tone::Neutral,
    Tone::Accent,
    Tone::Info,
    Tone::Success,
    Tone::Warning,
    Tone::Danger,
];

fn view(_: &(), cx: &mut Cx<()>) -> El {
    let t = tokens(cx);
    let mut badges = row();
    for (i, tone) in TONES.into_iter().enumerate() {
        let badge = Badge::new(format!("tone {i}")).tone(tone);
        let badge = if i % 2 == 0 {
            badge.pill()
        } else {
            badge.solid()
        };
        badges = badges.child(badge.build(t).key(format!("badge-{i}")));
    }
    badges
}

#[test]
fn every_tone_is_a_named_label_and_no_live_region_in_both_schemes() {
    for dark in [false, true] {
        let rt = runtime_in(dark, (), view);
        let tree = rt.accessibility_json();
        for i in 0..TONES.len() {
            let badge = node(&tree, &format!("badge-{i}"));
            assert_eq!(field(badge, "role"), Some("label"), "{badge:#}");
            assert_eq!(field(badge, "name"), Some(format!("tone {i}").as_str()));
            assert!(!has(badge, "focused"));
        }
        assert!(
            rt.elements()
                .iter()
                .filter(|e| e.key.as_deref().is_some_and(|k| k.starts_with("badge-")))
                .all(|e| !e.focusable)
        );
    }
}
