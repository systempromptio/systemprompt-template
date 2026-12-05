//! An inline artifact's head: its title, a line with its kind, its version
//! (a button that opens the versions held), Saving or Saved while an edit is
//! written, and Copied once a copy landed, and its controls: expand or
//! collapse, open in the work pane, copy and edit. Copy is offered for a
//! table and Edit for a text, table or list; each is shown disabled for every
//! other kind; no control is hidden.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::typography;
use systemprompt_ui_sections::artifact::{Artifact, ArtifactIntent, ArtifactSay, BodyKind};

use super::convert::kind_word;
use super::host::InlineHost;
use super::keys::part_key;
use super::{actions, edit_text, head_kept, live_line};

pub(super) fn head<S: 'static>(
    t: &Tokens,
    (locale, size): (Locale, SizeClass),
    (art, base, latest): (&Artifact, &str, bool),
    host: InlineHost<S>,
) -> El {
    let s = &t.layout.space;
    let title = typography::section_title(t, size, art.title.clone())
        .key(part_key(base, "title"))
        .level(3)
        .wrap()
        .shrink()
        .min_w(s.none);
    let mut facts = row()
        .key(part_key(base, "facts"))
        .gap(s.sm)
        .center_y()
        .child(
            typography::meta(t, size, kind_word(art.kind).text(locale)).key(part_key(base, "kind")),
        )
        .child(version_button(t, (locale, size), (art, base), host));
    let saving = if art.look.edit.writing.is_some() {
        Some(("saving", ArtifactSay::Saving))
    } else if art.look.edit.saved {
        Some(("saved", ArtifactSay::Saved))
    } else {
        None
    };
    if let Some((part, word)) = saving {
        let said = word.text(locale);
        facts = facts.child(
            typography::meta(t, size, said)
                .key(part_key(base, part))
                .role("status")
                .label(said),
        );
    }
    if art.look.copied {
        let said = ArtifactSay::Copied.text(locale);
        facts = facts.child(
            typography::meta(t, size, said)
                .key(part_key(base, "copied"))
                .role("status")
                .label(said),
        );
    }
    let controls = controls(t, (locale, size), (art, base, latest), host);
    let lead = col()
        .key(part_key(base, "lead"))
        .gap(s.xxs)
        .grow(1.0)
        .shrink()
        .min_w(s.none)
        .child(title)
        .child(facts);
    let head = if size == SizeClass::Compact {
        col().gap(s.xs).child(lead).child(controls)
    } else {
        row().gap(s.sm).center_y().child(lead).child(controls)
    };
    col()
        .key(part_key(base, "head-wrap"))
        .w_full()
        .gap(s.xs)
        .child(head.key(part_key(base, "head")).w_full())
        .children(head_kept::freshness(t, (locale, size), (art, base), host))
        .children(live_line::live_line(t, (locale, size), (art, base), host))
        .children(actions::action_row(
            t,
            (locale, size),
            (art, base, latest),
            host,
        ))
}

// Why: the version fact is the button that opens the versions this run
// holds; it keeps the fact's `-version` key.
fn version_button<S: 'static>(
    t: &Tokens,
    (locale, size): (Locale, SizeClass),
    (art, base): (&Artifact, &str),
    host: InlineHost<S>,
) -> El {
    let held = art.look.shelf.len().to_string();
    let n = art.version.to_string();
    let words = ArtifactSay::Versions.say(locale, &[("n", &n), ("held", &held)]);
    let id = art.id.clone();
    let open = art.look.versions_open;
    ButtonProps::new(part_key(base, "version"), words)
        .kind(ButtonKind::Ghost)
        .size(ButtonSize::Small)
        .view(t, move |state: &mut S| {
            let intent = if open {
                ArtifactIntent::CloseVersions(id.clone())
            } else {
                ArtifactIntent::OpenVersions(id.clone())
            };
            host.go(state, intent);
        })
        .min_h(crate::look::hit(t, size))
        .min_w(crate::look::hit(t, size))
}

fn controls<S: 'static>(
    t: &Tokens,
    (locale, size): (Locale, SizeClass),
    (art, base, latest): (&Artifact, &str, bool),
    host: InlineHost<S>,
) -> El {
    let s = &t.layout.space;
    let hit = crate::look::hit(t, size);
    let button = |part: &str, words: &str, intent: ArtifactIntent, enabled: bool| {
        ButtonProps::new(part_key(base, part), words)
            .kind(ButtonKind::Ghost)
            .size(ButtonSize::Small)
            .disabled(!enabled)
            .view(t, move |state: &mut S| host.go(state, intent.clone()))
            .min_h(hit)
            .min_w(hit)
    };
    let toggle = if art.look.expanded {
        ArtifactSay::Collapse
    } else {
        ArtifactSay::Expand
    };
    let id = &art.id;
    let table = art.kind == BodyKind::Table && art.body.is_some();
    row()
        .key(part_key(base, "controls"))
        .gap(s.xxs)
        .center_y()
        .child(button(
            "toggle",
            toggle.text(locale),
            ArtifactIntent::Toggle(id.clone()),
            latest && art.body.is_some(),
        ))
        .child(button(
            "open",
            ArtifactSay::OpenInPane.text(locale),
            ArtifactIntent::OpenInPane(id.clone()),
            true,
        ))
        .child(button(
            "copy",
            ArtifactSay::Copy.text(locale),
            ArtifactIntent::Copy(id.clone()),
            latest && table,
        ))
        .child(edit_text::edit_button(
            t,
            (locale, size),
            (art, base, latest),
            host,
        ))
        .child(head_kept::kept_controls(
            t,
            (locale, size),
            (art, base, latest),
            host,
        ))
}
