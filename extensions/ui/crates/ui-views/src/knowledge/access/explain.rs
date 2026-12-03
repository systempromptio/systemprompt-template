//! One person's effective access explained: the level they end with, or
//! that they have none, then each reason (a grant here, one inherited, a
//! role or group they hold, owning the space, being an administrator, or a
//! no-access grant that cuts what is inherited) with the level it gives.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col, row};
use systemprompt_ui_components::typography;

use super::model::{AccessExplanation, ExplainStep, ExplainVia, KnowledgeAccessView};
use super::words::AccessWords as W;
use super::{AccessDispatch, KnowledgeAccessIntent};

pub(super) fn explanation<S: 'static>(
    t: &Tokens,
    view: &KnowledgeAccessView,
    found: &AccessExplanation,
    (size, send): (SizeClass, AccessDispatch<S>),
) -> El {
    let l = view.locale;
    let s = &t.layout.space;
    let person = found.person.as_str();
    let title = W::ExplainOf.say(l, &[("name", person)]);
    let verdict = found.level.map_or_else(
        || W::ExplainNone.say(l, &[("name", person)]),
        |level| W::ExplainLevel.say(l, &[("name", person), ("level", level.word(l))]),
    );
    let close = ButtonProps::new("knowledge-access-explain-close", W::Close.text(l))
        .kind(ButtonKind::Ghost)
        .size(ButtonSize::Small)
        .view(t, move |st: &mut S| {
            send(st, KnowledgeAccessIntent::CloseExplain);
        });
    let mut steps = col()
        .key("knowledge-access-explain-steps")
        .role("list")
        .label(title.clone())
        .w_full()
        .gap(s.xs);
    for (i, step) in found.steps.iter().enumerate() {
        let words = step_words(view, step);
        steps = steps.child(
            typography::caption(t, size, words.clone())
                .key(format!("knowledge-access-explain-step-{i}"))
                .role("listitem")
                .label(words)
                .wrap(),
        );
    }
    col()
        .key("knowledge-access-explanation")
        .role("group")
        .label(title.clone())
        .live_region(LiveRegion::Polite)
        .w_full()
        .gap(s.xs)
        .child(
            row()
                .w_full()
                .gap(s.xs)
                .center_y()
                .child(typography::item_title(t, size, title).grow(1.0).shrink())
                .child(close),
        )
        .child(
            typography::body(t, size, verdict)
                .key("knowledge-access-explain-verdict")
                .wrap(),
        )
        .child(steps)
}

fn step_words(view: &KnowledgeAccessView, step: &ExplainStep) -> String {
    let l = view.locale;
    let via = match &step.via {
        ExplainVia::Own => W::ViaOwn.text(l).to_owned(),
        ExplainVia::Inherited { from } => W::ViaInherited.say(l, &[("from", from.as_str())]),
        ExplainVia::Role { name } => W::ViaRole.say(l, &[("name", name.as_str())]),
        ExplainVia::Group { name } => W::ViaGroup.say(l, &[("name", name.as_str())]),
        ExplainVia::Owner => W::ViaOwner.text(l).to_owned(),
        ExplainVia::Admin => W::ViaAdmin.text(l).to_owned(),
        ExplainVia::Cut { from } => W::ViaCut.say(l, &[("from", from.as_str())]),
    };
    W::ExplainStep.say(l, &[("via", via.as_str()), ("level", step.level.word(l))])
}
