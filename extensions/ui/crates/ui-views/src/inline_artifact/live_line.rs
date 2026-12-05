//! The one line a bound or acting artifact may need from the person, in
//! order: the agent's proposal to declare (naming the connector and its
//! tools), the declaring in flight, the connector's consent, a refusal in
//! words with what to do next, or fields the data no longer has. Focus never
//! starts on Allow; every answer is a plain button.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, row};
use systemprompt_ui_components::typography;
use systemprompt_ui_sections::artifact::{
    Artifact, ArtifactIntent, ArtifactSay, Consent, Declared, LiveRefusal,
};

use super::host::InlineHost;
use super::keys::kept_key;

enum Line {
    Propose(String),
    Declaring,
    Connector(String),
    Refused(LiveRefusal, String),
    Denied(String),
    Missing(usize),
}

fn pick(art: &Artifact) -> Option<Line> {
    let live = &art.look.kept.live;
    let server = server_of(art);
    if let Some(src) = &live.source {
        match src.declared {
            Declared::Proposed => return Some(Line::Propose(src.tools.join(", "))),
            Declared::Declaring => return Some(Line::Declaring),
            Declared::Unknown | Declared::Confirmed => {},
        }
    }
    if live.source.is_some() && live.consent == Consent::Asking {
        return Some(Line::Connector(server));
    }
    if let Some(refusal) = live.refused {
        return Some(Line::Refused(refusal, server));
    }
    if live.source.is_some() && live.consent == Consent::Denied {
        return Some(Line::Denied(server));
    }
    (!live.missing.is_empty()).then_some(Line::Missing(live.missing.len()))
}

fn server_of(art: &Artifact) -> String {
    art.look
        .kept
        .live
        .source
        .as_ref()
        .map(|s| s.server_name.clone())
        .unwrap_or_default()
}

fn refusal_words(locale: Locale, refusal: LiveRefusal, server: &str) -> String {
    let say = refusal.say().say(locale, &[("server", server)]);
    let next = refusal.next().say(locale, &[("server", server)]);
    format!("{say} {next}")
}

#[expect(
    clippy::too_many_lines,
    reason = "one element tree or match, read top to bottom"
)]
pub(super) fn live_line<S: 'static>(
    t: &Tokens,
    (locale, size): (Locale, SizeClass),
    (art, base): (&Artifact, &str),
    host: InlineHost<S>,
) -> Option<El> {
    let line = pick(art)?;
    let hit = crate::look::hit(t, size);
    let button = |part: &str, words: &str, intent: ArtifactIntent| {
        ButtonProps::new(kept_key(base, part), words)
            .kind(ButtonKind::Ghost)
            .size(ButtonSize::Small)
            .view(t, move |state: &mut S| host.go(state, intent.clone()))
            .min_h(hit)
            .min_w(hit)
    };
    let said = |words: String| {
        typography::meta(t, size, words)
            .wrap()
            .grow(1.0)
            .shrink()
            .min_w(t.layout.space.none)
    };
    let out = row()
        .key(kept_key(base, "live-line"))
        .w_full()
        .gap(t.layout.space.sm)
        .center_y();
    Some(match line {
        Line::Propose(tools) => out
            .child(said(ArtifactSay::DeclareLine.say(
                locale,
                &[("tools", &tools), ("server", &server_of(art))],
            )))
            .child(button(
                "declare-not-now",
                ArtifactSay::DeclareNotNow.text(locale),
                ArtifactIntent::DeclineDeclare(art.id.clone()),
            ))
            .child(button(
                "declare-allow",
                ArtifactSay::DeclareAllow.text(locale),
                ArtifactIntent::ConfirmDeclare(art.id.clone()),
            )),
        Line::Declaring => out
            .role("status")
            .child(said(ArtifactSay::Declaring.text(locale).to_owned())),
        Line::Connector(server) => out
            .child(said(
                ArtifactSay::ConnectorLine.say(locale, &[("server", &server)]),
            ))
            .child(button(
                "connector-deny",
                ArtifactSay::ConnectorDeny.text(locale),
                ArtifactIntent::DenyConnector(art.id.clone()),
            ))
            .child(button(
                "connector-allow",
                ArtifactSay::ConnectorAllow.text(locale),
                ArtifactIntent::AllowConnector(art.id.clone()),
            )),
        Line::Refused(refusal, server) => {
            let words = refusal_words(locale, refusal, &server);
            out.role("status")
                .live_region(LiveRegion::Polite)
                .label(words.clone())
                .child(said(words).key(kept_key(base, "live-problem")))
                .child(button(
                    "live-dismiss",
                    ArtifactSay::Dismiss.text(locale),
                    ArtifactIntent::DismissLiveProblem(art.id.clone()),
                ))
        },
        Line::Denied(server) => out.child(said(
            ArtifactSay::ConnectorDenied.say(locale, &[("server", &server)]),
        )),
        Line::Missing(n) => out.child(said(
            ArtifactSay::MissingFields.say(locale, &[("n", &n.to_string())]),
        )),
    })
}
