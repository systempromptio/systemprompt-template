//! The security notes: this computer's key to compare on the phone, what a
//! phone can and cannot do, and the warning when a paired phone's key has
//! changed.

use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::notice::{Callout, CalloutTone};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col};
use systemprompt_ui_components::typography;

use super::words::RemoteWords as W;
use super::{RemoteHost, RemoteIntent as I, RemotePageModel};

pub(super) fn section<S: 'static>(
    t: &Tokens,
    model: &RemotePageModel,
    host: RemoteHost<'_, S>,
    size: SizeClass,
) -> El {
    let l = model.locale;
    let send = host.send;
    let line = |key: &str, words: String| typography::body(t, size, words).key(key).wrap();
    let mut part = col()
        .key("remote-security")
        .role("group")
        .label(W::SecurityTitle.text(l))
        .w_full()
        .gap(t.layout.space.sm)
        .child(
            typography::section_title(t, size, W::SecurityTitle.text(l))
                .key("remote-security-title"),
        );
    if let Some(name) = &model.key_changed {
        part = part.child(
            Callout::new(
                "remote-key-changed",
                CalloutTone::Danger,
                W::KeyChangedTitle.say(l, &[("name", name.as_str())]),
                W::KeyChangedText.text(l),
            )
            .size_class(size)
            .action(W::KeyChangedAck.text(l), move |s: &mut S| {
                send(s, I::AcknowledgeKey);
            })
            .build(t)
            .live_region(LiveRegion::Assertive),
        );
    }
    if let Some(fingerprint) = &model.fingerprint {
        part = part
            .child(
                typography::mono(
                    t,
                    size,
                    W::Fingerprint.say(l, &[("fingerprint", fingerprint.as_str())]),
                )
                .key("remote-fingerprint")
                .wrap(),
            )
            .child(
                typography::meta(t, size, W::FingerprintHint.text(l))
                    .key("remote-fingerprint-hint")
                    .wrap(),
            );
    }
    part.child(line("remote-can", W::CanDo.text(l).to_owned()))
        .child(line("remote-cannot", W::CannotDo.text(l).to_owned()))
}
