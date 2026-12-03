//! The access panel put together: the title and the reader's own level,
//! the Git mirror notice, the state the answer is in (loading, offline,
//! refused, failed), the inheritance switch, the grants, the add row, a
//! failed change, and one person's explanation.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::notice::{Callout, CalloutTone, ConnectionStrip, InlineNotice};
use systemprompt_ui_components::skeleton::{RowKind, skeleton_list};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col};
use systemprompt_ui_components::typography;

use super::model::{AccessPhase, KnowledgeAccessView};
use super::words::AccessWords as W;
use super::{
    KnowledgeAccessFields, KnowledgeAccessHost, KnowledgeAccessIntent, add, explain, grants,
    inherit,
};

pub const KNOWLEDGE_ACCESS_KEY: &str = "knowledge-access";

// Why: placeholder rows while the grants load, about a short list.
const LOADING_ROWS: usize = 3;

// Why: overlays (the level and kind menus, the inheritance dialog) mount
// in `layer`, the overlay the host places at its root.
pub fn knowledge_access<S: 'static>(
    t: &Tokens,
    view: &KnowledgeAccessView,
    fields: KnowledgeAccessFields<'_>,
    host: KnowledgeAccessHost<S>,
    layer: &mut Vec<El>,
) -> El {
    let l = view.locale;
    let size = fields.size;
    let mut body = col()
        .key(KNOWLEDGE_ACCESS_KEY)
        .role("region")
        .label(W::Title.text(l))
        .w_full()
        .gap(t.layout.space.sm)
        .child(typography::section_title(t, size, W::Title.text(l)).key("knowledge-access-title"))
        .child(
            typography::caption(t, size, view.lede())
                .key("knowledge-access-lede")
                .wrap(),
        );
    if view.mirror {
        body = body.child(
            InlineNotice::new("knowledge-access-mirror", W::Mirror.text(l))
                .size_class(size)
                .build(t),
        );
    }
    match &view.phase {
        AccessPhase::Loading => {
            return body.child(skeleton_list(
                t,
                "knowledge-access-loading",
                W::Loading.text(l),
                RowKind::Subtitled,
                LOADING_ROWS,
            ));
        },
        AccessPhase::Refused => return body.child(refused(t, view, fields)),
        AccessPhase::Failed { cause } => return body.child(failed(t, view, (cause, fields), host)),
        AccessPhase::Offline { saved } => {
            body = body.child(
                ConnectionStrip::new(W::Offline.text(l))
                    .saved(saved.clone())
                    .size_class(size)
                    .build(t),
            );
        },
        AccessPhase::Ready => {},
    }
    content(t, view, fields, host, (body, layer))
}

fn content<S: 'static>(
    t: &Tokens,
    view: &KnowledgeAccessView,
    fields: KnowledgeAccessFields<'_>,
    host: KnowledgeAccessHost<S>,
    (mut body, layer): (El, &mut Vec<El>),
) -> El {
    let l = view.locale;
    let size = fields.size;
    if let Some(switch) = inherit::switch(t, view, host.send) {
        body = body.child(switch);
    }
    inherit::dialog(t, view, (size, host.send), layer);
    body = body.child(grants::grants(t, view, size, host.send, layer));
    if view.can_manage() {
        body = body.child(add::add(t, view, fields, host, layer));
    } else if view.phase == AccessPhase::Ready && !view.mirror {
        body = body.child(
            typography::caption(t, size, W::ReadOnly.text(l))
                .key("knowledge-access-read-only")
                .wrap(),
        );
    }
    if let Some(cause) = &view.failure {
        let send = host.send;
        body = body.child(
            col()
                .key("knowledge-access-failure")
                .w_full()
                .live_region(LiveRegion::Assertive)
                .child(
                    InlineNotice::new(
                        "knowledge-access-failed",
                        W::Failed.say(l, &[("cause", cause.as_str())]),
                    )
                    .size_class(size)
                    .action(W::Dismiss.text(l), move |s: &mut S| {
                        send(s, KnowledgeAccessIntent::DismissFailure);
                    })
                    .build(t),
                ),
        );
    }
    if let Some(explanation) = &view.explanation {
        body = body.child(explain::explanation(
            t,
            view,
            explanation,
            (size, host.send),
        ));
    }
    body
}

fn refused(t: &Tokens, view: &KnowledgeAccessView, fields: KnowledgeAccessFields<'_>) -> El {
    let l = view.locale;
    Callout::new(
        "knowledge-access-refused",
        CalloutTone::Info,
        W::RefusedTitle.text(l),
        W::RefusedCause.text(l),
    )
    .next_step(W::RefusedNext.text(l))
    .size_class(fields.size)
    .build(t)
    .live_region(LiveRegion::Polite)
}

fn failed<S: 'static>(
    t: &Tokens,
    view: &KnowledgeAccessView,
    (cause, fields): (&str, KnowledgeAccessFields<'_>),
    host: KnowledgeAccessHost<S>,
) -> El {
    let l = view.locale;
    let send = host.send;
    let retry = ButtonProps::new("knowledge-access-retry", W::Retry.text(l))
        .kind(ButtonKind::Secondary)
        .size(ButtonSize::Small)
        .view(t, move |s: &mut S| send(s, KnowledgeAccessIntent::Retry));
    col().key("knowledge-access-error").w_full().child(
        Callout::new(
            "knowledge-access-failed-state",
            CalloutTone::Danger,
            W::FailedTitle.text(l),
            cause.to_owned(),
        )
        .next_step(W::FailedNext.text(l))
        .size_class(fields.size)
        .build(t)
        .live_region(LiveRegion::Assertive)
        .child(retry),
    )
}
