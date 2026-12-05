//! An action button's call from an artifact, held in the composer's place
//! outside the block: what it runs, on which connector, with what, and the
//! two answers, Don't allow first. Enter never allows: the region swallows
//! it and the Allow button does too, so only a click or Space presses
//! Allow; Escape declines. The host spends the one-shot approval on Allow.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Key, KeyEvent, LiveRegion, Tx, col, row};
use systemprompt_ui_components::typography;

use super::frame::Held;
use super::{DockHost, DockIntent};
use crate::drive::live_page::LiveWords as W;
use crate::transcript::RowRef;

/// A tool call an artifact's action button asks to run, as the dock holds
/// it; `call` is `artifact:<row>:<action>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingArtifactAction {
    pub call: String,
    pub artifact: RowRef,
    pub action: String,
    pub artifact_title: String,
    pub label: String,
    pub server: String,
    pub server_name: String,
    pub tool: String,
    pub summary: Vec<(String, String)>,
    pub input: String,
    pub connector: bool,
    pub sending: bool,
    pub refused: Option<String>,
}

#[must_use]
pub fn artifact_action_deny_key(call: &str) -> String {
    format!("artifact-action-deny-{call}")
}

#[must_use]
pub fn artifact_action_allow_key(call: &str) -> String {
    format!("artifact-action-allow-{call}")
}

fn facts(t: &Tokens, (l, size): (Locale, SizeClass), a: &PendingArtifactAction) -> El {
    let s = &t.layout.space;
    let mut facts = col()
        .key(format!("artifact-action-facts-{}", a.call))
        .role("group")
        .w_full()
        .gap(s.xxs)
        .child(typography::body_strong(t, size, a.artifact_title.clone()).wrap())
        .child(
            typography::body(
                t,
                size,
                W::ConfirmText.say(l, &[("tool", &a.tool), ("server", &a.server_name)]),
            )
            .wrap()
            .w_full(),
        );
    for (i, (name, value)) in a.summary.iter().enumerate() {
        facts = facts.child(
            typography::meta(t, size, format!("{name}: {value}"))
                .key(format!("artifact-action-fact-{}-{i}", a.call))
                .wrap(),
        );
    }
    if a.connector {
        facts = facts.child(
            typography::meta(
                t,
                size,
                W::ConfirmConnector.say(l, &[("server", &a.server_name)]),
            )
            .wrap(),
        );
    }
    if let Some(refused) = &a.refused {
        facts = facts.child(
            typography::meta(t, size, refused.clone())
                .key(format!("artifact-action-refused-{}", a.call))
                .role("alert")
                .live_region(LiveRegion::Assertive)
                .wrap(),
        );
    }
    facts
}

// Why: Deny comes first and is where focus starts; Allow swallows Enter so
// a held or stray Return never spends the approval.
fn answers<S: 'static>(
    t: &Tokens,
    (l, size): (Locale, SizeClass),
    a: &PendingArtifactAction,
    host: DockHost<S>,
) -> El {
    let send = host.send;
    let hit = crate::look::hit(t, size);
    let (deny_row, allow_row) = (RowRef(a.call.clone()), RowRef(a.call.clone()));
    let deny = ButtonProps::new(artifact_action_deny_key(&a.call), W::Deny.text(l))
        .kind(ButtonKind::Secondary)
        .disabled(a.sending)
        .view(t, move |state: &mut S| {
            send(state, DockIntent::deny(deny_row.clone()));
        })
        .min_h(hit);
    let allow = ButtonProps::new(artifact_action_allow_key(&a.call), W::AllowOnce.text(l))
        .kind(ButtonKind::Primary)
        .disabled(a.sending)
        .view(t, move |state: &mut S| {
            send(state, DockIntent::Approve(allow_row.clone()));
        })
        .busy(a.sending)
        .min_h(hit)
        .on_key(|_: &mut S, ev: &KeyEvent, _: &mut Tx| ev.key == Key::Enter);
    row()
        .key(format!("artifact-action-answers-{}", a.call))
        .gap(t.layout.space.sm)
        .center_y()
        .child(deny)
        .child(allow)
}

pub(super) fn held<S: 'static>(
    (t, l): (&Tokens, Locale),
    a: &PendingArtifactAction,
    size: SizeClass,
    host: DockHost<S>,
) -> Held {
    let mut held = Held::new(l, W::ConfirmTitle.text(l));
    held.lead = Some(a.label.clone());
    held.busy = a.sending;
    held.body.push(artifact_action_view(t, (l, size), a, host));
    held
}

pub(super) fn artifact_action_view<S: 'static>(
    t: &Tokens,
    (locale, size): (Locale, SizeClass),
    a: &PendingArtifactAction,
    host: DockHost<S>,
) -> El {
    col()
        .key(format!("artifact-action-{}", a.call))
        .w_full()
        .gap(t.layout.space.sm)
        .child(facts(t, (locale, size), a))
        .child(answers(t, (locale, size), a, host))
}
