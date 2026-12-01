//! The key review, in the words and shape the desktop's sign-in draws it:
//! each fingerprint in the mono face, grouped in fours so it can be read
//! aloud; Trust and Cancel on a first key; on a changed key the sentence on
//! what a change can mean, both keys, Trust the new key and Sign out.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::notice::{Callout, CalloutTone};
use systemprompt_ui_components::theme::rune::{El, LiveRegion};
use systemprompt_ui_components::typography::mono;

use super::{Step, button, words};
use crate::state::{Intent, PhoneState};
use crate::view::Ctx;

const TITLE: &str = "Trust this instance";
const CHANGED: &str = "The instance's key changed";
const CHANGED_CAUSE: &str = "This instance's signing key has changed, which can mean the instance was reinstalled or that something is intercepting it.";
const CHANGED_NEXT: &str = "Trust it only if your administrator says the key was replaced.";
const OFFERED: &str = "Offered key";
const PINNED: &str = "Trusted key";

fn grouped(fingerprint: &str) -> String {
    let (scheme, hex) = fingerprint.split_once(':').unwrap_or(("", fingerprint));
    let chars: Vec<char> = hex.chars().collect();
    let groups: Vec<String> = chars
        .chunks(4)
        .map(|group| group.iter().collect())
        .collect();
    let joined = groups.join(" ");
    if scheme.is_empty() {
        joined
    } else {
        format!("{scheme} {joined}")
    }
}

fn fingerprint(c: &Ctx<'_>, key: &str, which: &str, value: &str) -> El {
    let line = format!("{which}: {}", grouped(value));
    mono(c.t, c.size, line.clone())
        .key(key.to_owned())
        .label(line)
        .wrap()
        .w_full()
}

fn trust(c: &Ctx<'_>, label: &str) -> El {
    button(
        c,
        ("trust", label),
        ButtonKind::Primary,
        |s: &mut PhoneState| {
            s.send(Intent::TrustKey);
        },
    )
}

fn leave(c: &Ctx<'_>, key: &str, label: &str) -> El {
    button(c, (key, label), ButtonKind::Ghost, |s: &mut PhoneState| {
        s.send(Intent::SignOut);
    })
}

pub(super) fn review(c: &Ctx<'_>, instance: &str, offered: &str, pinned: Option<&String>) -> Step {
    let offered_line = fingerprint(c, "fingerprint", OFFERED, offered);
    let Some(pinned) = pinned else {
        return Step {
            heading: TITLE.to_owned(),
            body: vec![
                words(
                    c,
                    format!(
                        "{instance} signs the policy it sends with this key. Trust it if it matches the fingerprint your administrator gave you."
                    ),
                ),
                offered_line,
            ],
            actions: vec![trust(c, "Trust"), leave(c, "cancel-key", "Cancel")],
        };
    };
    Step {
        heading: TITLE.to_owned(),
        body: vec![
            Callout::new("key-changed", CalloutTone::Danger, CHANGED, CHANGED_CAUSE)
                .next_step(CHANGED_NEXT)
                .size_class(c.size)
                .build(c.t)
                .live_region(LiveRegion::Assertive),
            fingerprint(c, "fingerprint-pinned", PINNED, pinned),
            offered_line,
        ],
        actions: vec![
            trust(c, "Trust the new key"),
            leave(c, "signin-out", "Sign out"),
        ],
    }
}
