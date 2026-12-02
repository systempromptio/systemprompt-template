//! The signature moments (section 4.2), each with effects on and off, so
//! each can be seen and gated. Each lies where the bar lists it, so the
//! native rules pass: the shimmer in a session header while a run is in
//! flight, the wash on the empty session page, the Surfaces figure on the
//! splash, the arrival glow on a permission request's card and the drop
//! glow on the composer.

use systemprompt_ui_components::ambient;
use systemprompt_ui_components::effects::{self, Extras};
use systemprompt_ui_components::environment::{self, Environment};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, text};

use crate::story::{Story, page};

const CARD_ROWS_WIDE: f32 = 8.0;
const CARD_ROWS_TALL: f32 = 3.0;
const WASH: &str = "ambient-wash";

// Why: a GPU renderer on a focused window with nothing asking for less: the
// signature moments run.
const EFFECTS: Environment = Environment {
    material: true,
    translucent: true,
    effects: true,
    reduced_motion: false,
};

fn env(on: bool) {
    environment::set(if on { EFFECTS } else { Environment::default() });
}

fn label(t: &Tokens) -> El {
    text("Thinking")
        .key("thinking")
        .font(t.kit.ty.ui)
        .color(t.kit.c.text_muted)
}

fn card(t: &Tokens, key: &str) -> El {
    col()
        .key(key.to_owned())
        .w(t.layout.row_tall * CARD_ROWS_WIDE)
        .h(t.layout.row_tall * CARD_ROWS_TALL)
        .fill(t.kit.c.layer_01)
}

fn shimmer(t: &Tokens, on: bool) -> El {
    env(on);
    let header = col()
        .key("session-header")
        .child(effects::shimmer(t, label(t)));
    page(t, header)
}

fn aurora(t: &Tokens, on: bool) -> El {
    env(on);
    let mut empty = card(t, "empty-session");
    if let Some(wash) = effects::aurora_with(t, WASH, &Extras::default()) {
        empty = empty.child(wash);
    }
    page(t, empty)
}

// Why: the splash's ambient moment, the Surfaces figure, on a part keyed
// as the splash, so the native rules read it where 4.2 lists it. Still,
// it is the same figure with nothing travelling.
fn surfaces(t: &Tokens, on: bool) -> El {
    env(on);
    let splash = col().key("signin").child(ambient::surfaces(t, WASH, on));
    page(t, splash)
}

fn arrival(t: &Tokens, on: bool) -> El {
    env(on);
    page(t, effects::arrival(t, card(t, "dock-card")))
}

fn drop_target(t: &Tokens, on: bool) -> El {
    env(on);
    page(t, effects::drop_target(t, card(t, "composer-field"), true))
}

pub(super) const STORIES: &[Story] = &[
    story!(
        "effects/shimmer",
        "Effects, shimmer",
        "thinking",
        "The thinking shimmer over the header's label while a run waits (S1).",
        |t, _| shimmer(t, true)
    ),
    story!(
        "effects/shimmer-off",
        "Effects, shimmer off",
        "thinking",
        "With effects off the label is drawn as it is, with no shimmer.",
        |t, _| shimmer(t, false)
    ),
    story!(
        "effects/aurora",
        "Effects, aurora",
        "empty-session",
        "The aurora wash drifting over the empty session page (S2).",
        |t, _| aurora(t, true)
    ),
    story!(
        "effects/aurora-off",
        "Effects, aurora off",
        "empty-session",
        "With effects off the page holds no wash.",
        |t, _| aurora(t, false)
    ),
    story!(
        "effects/surfaces",
        "Effects, Surfaces",
        "signin",
        "The splash's Surfaces figure with requests and decisions travelling its lines (S2).",
        |t, _| surfaces(t, true)
    ),
    story!(
        "effects/surfaces-still",
        "Effects, Surfaces still",
        "signin",
        "With effects off the same figure stands still: hub, surfaces and lines, nothing travelling.",
        |t, _| surfaces(t, false)
    ),
    story!(
        "effects/arrival",
        "Effects, arrival",
        "dock-card",
        "A permission request after its one arrival glow (S3).",
        |t, _| arrival(t, true)
    ),
    story!(
        "effects/arrival-off",
        "Effects, arrival off",
        "dock-card",
        "With effects off the request arrives with no glow.",
        |t, _| arrival(t, false)
    ),
    story!(
        "effects/drop-target",
        "Effects, drop target",
        "composer-field",
        "The composer's edge glows while files are dragged over the window (S4).",
        |t, _| drop_target(t, true)
    ),
    story!(
        "effects/drop-target-off",
        "Effects, drop target off",
        "composer-field",
        "With effects off a drag lights nothing.",
        |t, _| drop_target(t, false)
    ),
];
