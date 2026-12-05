//! An inline artifact's kept controls and its freshness. Keep writes the
//! artifact to the Drive (Kept once it is there, Keeping while it is
//! written, Update kept copy after an edit landed); Pin and Open in Drive
//! wait for a kept copy and are drawn disabled until then; no control is
//! hidden. A bound artifact shows when its data was read, with Refresh, the
//! person's own press.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::freshness::{Fresh, FreshnessBadge};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, row};
use systemprompt_ui_sections::artifact::{
    Artifact, ArtifactIntent, ArtifactSay, Freshness, KeepPhase,
};

use super::host::InlineHost;
use super::keys::kept_key;

const fn keep_word(art: &Artifact) -> (ArtifactSay, bool) {
    let kept = &art.look.kept;
    match &kept.phase {
        KeepPhase::Unkept | KeepPhase::Failed(_) => (ArtifactSay::Keep, true),
        KeepPhase::Keeping => (ArtifactSay::Keeping, false),
        KeepPhase::Kept(_) if art.look.edit.saved => (ArtifactSay::UpdateKept, true),
        KeepPhase::Kept(_) => (ArtifactSay::KeptWord, false),
    }
}

pub(super) fn kept_controls<S: 'static>(
    t: &Tokens,
    (locale, size): (Locale, SizeClass),
    (art, base, latest): (&Artifact, &str, bool),
    host: InlineHost<S>,
) -> El {
    let hit = crate::look::hit(t, size);
    let button = |part: &str, words: &str, intent: ArtifactIntent, enabled: bool| {
        ButtonProps::new(kept_key(base, part), words)
            .kind(ButtonKind::Ghost)
            .size(ButtonSize::Small)
            .disabled(!enabled)
            .view(t, move |state: &mut S| host.go(state, intent.clone()))
            .min_h(hit)
            .min_w(hit)
    };
    let id = &art.id;
    let kept = art.look.kept.document().is_some();
    let (keep, can_keep) = keep_word(art);
    let (pin, pin_intent) = if art.look.kept.pinned {
        (ArtifactSay::Unpin, ArtifactIntent::Unpin(id.clone()))
    } else {
        (ArtifactSay::Pin, ArtifactIntent::Pin(id.clone()))
    };
    row()
        .key(kept_key(base, "controls"))
        .gap(t.layout.space.xxs)
        .center_y()
        .child(button(
            "keep",
            keep.text(locale),
            ArtifactIntent::Keep(id.clone()),
            latest && can_keep && art.body.is_some(),
        ))
        .child(button("pin", pin.text(locale), pin_intent, latest && kept))
        .child(button(
            "open-in-drive",
            ArtifactSay::OpenInDrive.text(locale),
            ArtifactIntent::OpenInDrive(id.clone()),
            kept,
        ))
}

const fn fresh_of(f: Freshness) -> Fresh {
    match f {
        Freshness::Never => Fresh::Never,
        Freshness::Fresh => Fresh::Current,
        Freshness::Stale => Fresh::Stale,
        Freshness::Refreshing => Fresh::Refreshing,
        Freshness::Failed => Fresh::Failed,
    }
}

pub(super) fn freshness<S: 'static>(
    t: &Tokens,
    (locale, size): (Locale, SizeClass),
    (art, base): (&Artifact, &str),
    host: InlineHost<S>,
) -> Option<El> {
    let live = &art.look.kept.live;
    live.source.as_ref()?;
    let state = if art.look.kept.document().is_none() {
        Fresh::Withheld
    } else {
        fresh_of(live.fresh)
    };
    let mut badge = FreshnessBadge::new(kept_key(base, "freshness"), state);
    if let Some(stamp) = &live.stamp {
        badge = badge.at(stamp.shown.clone());
    }
    if let (Fresh::Failed, Some(refusal)) = (state, live.refused) {
        badge = badge.reason(refusal.say().text(locale));
    }
    let id = art.id.clone();
    Some(badge.build(t, size, locale, move |s: &mut S| {
        host.go(s, ArtifactIntent::Refresh(id.clone()));
    }))
}
