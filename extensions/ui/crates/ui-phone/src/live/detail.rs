//! The one run and the one conversation open now: each opened surface is
//! watched, and the watch of the one it replaces is cancelled outside the
//! lock.

use std::sync::Arc;

use systemprompt_identifiers::ContextId;
use systemprompt_mobile::MobileError;

use super::act::surface;
use super::{Inner, Sink};

pub(super) async fn open_run(inner: &Arc<Inner>, context: ContextId) -> Result<(), MobileError> {
    let run = surface(inner, |s| s.runs.as_ref())?.open(context).await?;
    let watch = run.watch(Sink::of(inner)).await?;
    let mut surfaces = inner.surfaces();
    surfaces.run = Some(run);
    let old = surfaces.detail_watches.run.replace(watch);
    drop(surfaces);
    if let Some(old) = old {
        old.cancel();
    }
    Ok(())
}

// Why: the conversation on screen is let go before another starts or
// opens, so a send queued behind a start that failed finds none (and says
// so) rather than going to the conversation opened before.
pub(super) fn leave_conversation(inner: &Inner) {
    let mut surfaces = inner.surfaces();
    surfaces.conversation = None;
    let watch = surfaces.detail_watches.conversation.take();
    drop(surfaces);
    if let Some(watch) = watch {
        watch.cancel();
    }
}

pub(super) async fn follow_conversation(
    inner: &Arc<Inner>,
    conversation: Arc<systemprompt_mobile::ChatConversation>,
) -> Result<(), MobileError> {
    let watch = conversation.watch(Sink::of(inner)).await?;
    let mut surfaces = inner.surfaces();
    surfaces.conversation = Some(conversation);
    let old = surfaces.detail_watches.conversation.replace(watch);
    drop(surfaces);
    if let Some(old) = old {
        old.cancel();
    }
    Ok(())
}
