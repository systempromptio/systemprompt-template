//! One request as grouped content: the call with its agent, its redacted
//! input on the code band, what an allow would grant and when it lapses,
//! then one filled Allow, the host's lasting allow and a quiet Deny, with or
//! without a typed reason. An answer shows in flight with the others waiting;
//! a refusal is drawn on the request, and an allow that widens the sandbox
//! asks once more.

use systemprompt_ui_components::avatar::Avatar;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::notice::{Callout, CalloutTone, InlineNotice};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, TextEdit, col, row};
use systemprompt_ui_components::typography;

use super::answers::{answers, reason_stage, widening_cards};
use super::strings::{self, ApprovalWords as W, word};
use super::{
    ApprovalsHost, RecentApproval, RequestFace, RequestModel, WaitingApproval, WaitingRequest,
};
use crate::compact::skeleton_card;
use crate::governance::ago_in;
use crate::notifications::age;

pub const REQUEST_KEY: &str = "approval-request";

/// Where the second confirmation of a widening allow is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Confirming {
    // Why: on the request itself, over its actions.
    Inline,
    // Why: the host shows [`widening_cards`] its own way (a sheet).
    Host,
}

type Cx = (SizeClass, Locale);

fn card(t: &Tokens, label: &str) -> El {
    let sp = &t.layout.space;
    col()
        .key(REQUEST_KEY)
        .role("group")
        .label(label.to_owned())
        .w_full()
        .padding(sp.md)
        .gap(sp.sm)
        .fill(t.phone.grouped_card)
        .radius(t.kit.radius.md)
}

fn facts(t: &Tokens, request: &WaitingApproval, (size, l): Cx) -> El {
    let sp = &t.layout.space;
    let asked_by = W::AskedBy.say(l, &[("agent", &request.agent)]);
    let head = row()
        .key("request-head")
        .w_full()
        .min_h(size.hit_target(t))
        .gap(sp.sm)
        .center_y()
        .child(Avatar::new(request.agent.clone(), request.agent.clone()).build(t))
        .child(
            col()
                .grow(1.0)
                .shrink()
                .min_w(sp.none)
                .child(
                    typography::item_title(t, size, request.tool.clone())
                        .key("request-tool")
                        .wrap(),
                )
                .child(typography::meta(t, size, asked_by).key("request-agent")),
        );
    let band = col()
        .key("request-summary-band")
        .w_full()
        .padding(sp.sm)
        .radius(t.layout.control_radius)
        .fill(t.phone.code_band)
        .child(
            typography::mono(t, size, request.summary.clone())
                .key("request-summary")
                .wrap(),
        );
    let when = W::AskedWhen.say(
        l,
        &[
            ("when", &ago_in(l, age(request.asked))),
            ("lapses", &strings::lapses(l, request.lapses_in_ms)),
        ],
    );
    card(t, &strings::waiting_label(l, &request.tool, &request.agent))
        .child(head)
        .child(band)
        .children(request.widening.as_ref().map(|widening| {
            typography::body(t, size, strings::grant(l, widening))
                .key("request-grant")
                .wrap()
        }))
        .children(request.rule.as_ref().map(|rule| {
            typography::meta(t, size, W::HeldBy.say(l, &[("rule", rule)]))
                .key("request-rule")
                .wrap()
        }))
        .child(typography::meta(t, size, when).key("request-times").wrap())
}

fn resolved(t: &Tokens, decided: &RecentApproval, (size, l): Cx) -> El {
    let words = W::Decided.say(
        l,
        &[
            ("outcome", &strings::ended(l, decided)),
            ("when", &ago_in(l, age(decided.ago))),
        ],
    );
    card(t, &decided.tool)
        .child(
            typography::item_title(t, size, decided.tool.clone())
                .key("request-tool")
                .wrap(),
        )
        .child(
            typography::mono(t, size, decided.summary.clone())
                .key("request-summary")
                .wrap(),
        )
        .child(
            typography::body(t, size, words.clone())
                .key("resolved")
                .role("status")
                .label(words)
                .wrap()
                .live_region(LiveRegion::Polite),
        )
}

fn waiting_cards<S: 'static>(
    t: &Tokens,
    waiting: &WaitingRequest,
    reason: &TextEdit,
    cx: Cx,
    (host, confirming): (ApprovalsHost<S>, Confirming),
) -> Vec<El> {
    let (size, l) = cx;
    let mut out = vec![facts(t, &waiting.request, cx)];
    if let Some(why) = &waiting.fault {
        out.push(
            Callout::new(
                "refused",
                CalloutTone::Danger,
                word(l, W::NotSent),
                why.clone(),
            )
            .next_step(word(l, W::StillWaiting))
            .size_class(size)
            .build(t)
            .live_region(LiveRegion::Assertive),
        );
    }
    if waiting.reasoning {
        out.extend(reason_stage(t, waiting, reason, cx, host));
    } else if waiting.confirming && confirming == Confirming::Inline {
        out.extend(widening_cards(t, waiting, cx, host.send));
    } else {
        out.extend(answers(t, waiting, cx, host.send));
    }
    out
}

// Why: `reason` is the section's reason field, lent beside the model so
// the field draws what is typed.
pub fn request_cards<S: 'static>(
    t: &Tokens,
    model: &RequestModel,
    reason: &TextEdit,
    size: SizeClass,
    host: (ApprovalsHost<S>, Confirming),
) -> Vec<El> {
    let l = model.locale;
    match &model.face {
        RequestFace::Loading => vec![skeleton_card(
            t,
            "request-loading",
            word(l, W::Loading),
            None,
        )],
        RequestFace::Waiting(waiting) => waiting_cards(t, waiting, reason, (size, l), host),
        RequestFace::Decided(decided) => vec![resolved(t, decided, (size, l))],
        RequestFace::Gone => vec![
            InlineNotice::new("request-gone", word(l, W::Gone))
                .size_class(size)
                .build(t),
        ],
    }
}
