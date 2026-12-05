//! A call the conversation holds for a decision, drawn inline in the
//! transcript: what wants to run, for which agent, and Allow or Deny where
//! the host decides approvals. The call is the Approvals section's own; a
//! press is its intent.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, TextStyle, col, row, text};
use systemprompt_ui_components::typography::{meta, mono};
use systemprompt_ui_sections::approvals::ApprovalsIntent;
use systemprompt_ui_sections::approvals::model::WaitingApproval;
use systemprompt_ui_sections::conversation::naming::agent_display;

use super::strings::ConversationWords as W;

fn button<P: 'static>(
    t: &Tokens,
    size: SizeClass,
    (key, words, kind): (String, &str, ButtonKind),
    decide: fn(&mut P, ApprovalsIntent),
    intent: ApprovalsIntent,
) -> El {
    let control = if size.is_compact() {
        ButtonSize::Large
    } else {
        ButtonSize::Medium
    };
    let hit = size.hit_target(t);
    ButtonProps::new(key, words)
        .size(control)
        .kind(kind)
        .view(t, move |p: &mut P| decide(p, intent.clone()))
        .min_h(hit)
        .min_w(hit)
        .grow(1.0)
}

#[expect(
    clippy::too_many_lines,
    reason = "one element tree or match, read top to bottom"
)]
pub(super) fn held<P: 'static>(
    t: &Tokens,
    locale: Locale,
    size: SizeClass,
    call: &WaitingApproval,
    decide: Option<fn(&mut P, ApprovalsIntent)>,
) -> El {
    let p = &t.phone;
    let sp = &t.layout.space;
    let strong = TextStyle {
        weight: t.headings.title.weight,
        ..t.kit.ty.body
    };
    let label = W::HeldLabel.say(
        locale,
        &[
            ("tool", call.tool.as_str()),
            ("summary", call.summary.as_str()),
        ],
    );
    let mut card = col()
        .key(format!("held-{}", call.call))
        .w_full()
        .padding(sp.md)
        .gap(sp.sm)
        .fill(p.grouped_card)
        .border(t.layout.hairline, p.hairline)
        .radius(t.kit.radius.md)
        .role("group")
        .label(label)
        .child(
            row()
                .key("held-head")
                .w_full()
                .gap(sp.xs)
                .center_y()
                .a11y_hidden()
                .child(text(call.tool.clone()).font(strong).color(p.text_strong))
                .child(
                    meta(t, size, agent_display(&call.agent))
                        .color(p.text_tertiary)
                        .truncate()
                        .shrink(),
                ),
        )
        .child(
            mono(t, size, call.summary.clone())
                .key("held-summary")
                .color(p.text_secondary)
                .wrap()
                .a11y_hidden(),
        );
    if let Some(decide) = decide {
        let allow = (
            format!("held-allow-{}", call.call),
            W::Allow.text(locale),
            ButtonKind::Primary,
        );
        let deny = (
            format!("held-deny-{}", call.call),
            W::Deny.text(locale),
            ButtonKind::Secondary,
        );
        card = card.child(
            row()
                .key("held-actions")
                .w_full()
                .gap(sp.xs)
                .child(button(
                    t,
                    size,
                    allow,
                    decide,
                    ApprovalsIntent::Allow(call.call.clone()),
                ))
                .child(button(
                    t,
                    size,
                    deny,
                    decide,
                    ApprovalsIntent::Deny(call.call.clone()),
                )),
        );
    }
    card
}
