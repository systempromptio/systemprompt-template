//! The tree kept current while the page shows: read again on a cadence, so
//! a change made elsewhere reaches the tree without a change made here.

use std::time::Duration;

use super::super::{Effect, LiveApp};
use super::effect::KnowledgeEffect;
use super::tree_intents::read_tree;

// Why: how long the tree may stand before it is read again.
pub(super) const FOLLOW: Duration = Duration::from_secs(30);

pub(super) fn start(app: &mut LiveApp) {
    app.knowledge.follow_round += 1;
    let round = app.knowledge.follow_round;
    app.push(Effect::Knowledge(KnowledgeEffect::Follow {
        round,
        after: FOLLOW,
    }));
}

pub(super) fn on_follow(app: &mut LiveApp, round: u64) {
    if round != app.knowledge.follow_round || !super::is_open(app) {
        return;
    }
    read_tree(app);
    start(app);
}
