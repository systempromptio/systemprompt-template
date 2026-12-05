//! An artifact's action buttons, one per action it holds. A press asks:
//! a tool's call waits on the person in the conversation's dock, outside
//! the block, and a prompt goes back to the chat. Every button waits while
//! one action is asked or running, and the running one says so.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, row};
use systemprompt_ui_sections::artifact::{Artifact, ArtifactIntent, ArtifactSay};

use super::host::InlineHost;
use super::keys::kept_key;

pub(super) fn action_row<S: 'static>(
    t: &Tokens,
    (locale, size): (Locale, SizeClass),
    (art, base, latest): (&Artifact, &str, bool),
    host: InlineHost<S>,
) -> Option<El> {
    let live = &art.look.kept.live;
    if live.actions.is_empty() {
        return None;
    }
    let busy = live.asking.is_some() || live.running.is_some();
    let hit = crate::look::hit(t, size);
    let mut out = row()
        .key(kept_key(base, "actions"))
        .role("group")
        .gap(t.layout.space.xxs)
        .center_y();
    for action in &live.actions {
        let running = live.running.as_deref() == Some(action.id.as_str());
        let words = if running {
            ArtifactSay::ActionRunning.text(locale).to_owned()
        } else {
            action.label.clone()
        };
        let intent = ArtifactIntent::RunAction {
            id: art.id.clone(),
            action: action.id.clone(),
        };
        out = out.child(
            ButtonProps::new(kept_key(base, &format!("action-{}", action.id)), words)
                .kind(ButtonKind::Ghost)
                .size(ButtonSize::Small)
                .disabled(busy || !latest)
                .view(t, move |state: &mut S| host.go(state, intent.clone()))
                .busy(running)
                .min_h(hit)
                .min_w(hit),
        );
    }
    Some(out)
}
