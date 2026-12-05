//! The key review, in the words and shape the desktop's sign-in draws it.
//!
//! Each fingerprint in the mono face, grouped in fours so it can be read aloud;
//! Trust and Cancel on a first key; on a changed key the sentence on what a
//! change can mean, both keys, Trust the new key and Sign out.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::notice::{Callout, CalloutTone};
use systemprompt_ui_components::theme::rune::{El, LiveRegion};
use systemprompt_ui_components::typography::mono;

use super::words::PhoneSignInWords as W;
use super::{Step, button, words};
use crate::state::{Intent, PhoneState};
use crate::view::Ctx;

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
    let line = W::NamedValue.say(c.locale, &[("name", which), ("value", &grouped(value))]);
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
    let offered_line = fingerprint(c, "fingerprint", W::OfferedKey.text(c.locale), offered);
    let Some(pinned) = pinned else {
        return Step {
            heading: W::TrustTitle.text(c.locale).to_owned(),
            body: vec![
                words(c, W::KeyBody.say(c.locale, &[("instance", instance)])),
                offered_line,
            ],
            actions: vec![
                trust(c, W::Trust.text(c.locale)),
                leave(c, "cancel-key", W::Cancel.text(c.locale)),
            ],
        };
    };
    Step {
        heading: W::TrustTitle.text(c.locale).to_owned(),
        body: vec![
            Callout::new(
                "key-changed",
                CalloutTone::Danger,
                W::KeyChanged.text(c.locale),
                W::KeyChangedCause.text(c.locale),
            )
            .next_step(W::KeyChangedNext.text(c.locale))
            .size_class(c.size)
            .build(c.t)
            .live_region(LiveRegion::Assertive),
            fingerprint(
                c,
                "fingerprint-pinned",
                W::TrustedKey.text(c.locale),
                pinned,
            ),
            offered_line,
        ],
        actions: vec![
            trust(c, W::TrustNewKey.text(c.locale)),
            leave(c, "signin-out", W::SignOut.text(c.locale)),
        ],
    }
}
