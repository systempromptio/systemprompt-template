//! What a reply did, as cards in the transcript: its tool calls folded into
//! one disclosure row, a plan as a checklist, and something it made as a
//! card that opens on its own page.

use systemprompt_ui_components::grouped::glyphs;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, TextStyle, col, el, icon, row, text};
use systemprompt_ui_components::theme::rune_kit::glyphs as kit_glyphs;
use systemprompt_ui_components::typography::{body, meta, mono};
use systemprompt_ui_components::{focus, motion};
use systemprompt_ui_sections::conversation::model::{
    ArtifactCard, PlanStep, StepStanding, ToolCall, ToolStanding,
};
use systemprompt_ui_sections::conversation::{ConversationIntent as I, ConversationPort};

use super::Dispatch;
use super::strings::ConversationWords as W;

fn tools_words(locale: Locale, calls: &[ToolCall]) -> String {
    let busy = calls
        .iter()
        .rev()
        .find(|call| call.standing == ToolStanding::Running);
    match (calls, busy) {
        (_, Some(call)) => W::RunningTool.say(locale, &[("name", call.name.as_str())]),
        ([call], None) => W::UsedTool.say(locale, &[("name", call.name.as_str())]),
        (all, None) => W::UsedTools.say(locale, &[("count", all.len().to_string().as_str())]),
    }
}

fn call_row(t: &Tokens, (locale, size): (Locale, SizeClass), at: usize, call: &ToolCall) -> El {
    let p = &t.phone;
    let said = match call.standing {
        ToolStanding::Done => W::ToolDone,
        ToolStanding::Running => W::ToolRunning,
    };
    let mut item = col()
        .key(format!("tool-{at}"))
        .w_full()
        .label(said.say(locale, &[("name", call.name.as_str())]))
        .child(
            mono(t, size, call.name.clone())
                .color(p.text_secondary)
                .a11y_hidden(),
        );
    if !call.detail.trim().is_empty() {
        item = item.child(
            mono(t, size, call.detail.clone())
                .key("tool-detail")
                .color(p.text_tertiary)
                .wrap(),
        );
    }
    item
}

// Why: folded by default; a run of one call with nothing to show beyond its
// name is said in its head alone and does not open.
pub(super) fn tools<P: ConversationPort + 'static>(
    t: &Tokens,
    locale: Locale,
    (index, size, open): (usize, SizeClass, bool),
    calls: &[ToolCall],
    send: Dispatch<P>,
) -> El {
    let p = &t.phone;
    let sp = &t.layout.space;
    let words = tools_words(locale, calls);
    let folds = calls.len() > 1 || calls.iter().any(|call| !call.detail.trim().is_empty());
    let glyph = if open {
        t.kit.glyph.chevron_down
    } else {
        &glyphs::CHEVRON_RIGHT
    };
    let mut head = row()
        .key(format!("tools-{index}"))
        .label(words.clone())
        .min_h(size.hit_target(t))
        .gap(sp.xxs)
        .center_y()
        .child(meta(t, size, words).color(p.text_tertiary).a11y_hidden());
    if folds {
        head = head
            .child(icon(glyph, t.icons.sm).color(p.text_tertiary).a11y_hidden())
            .role("button")
            .expanded(open)
            .focusable(true)
            .on_press(move |p: &mut P| send(p, I::ToggleTools(index)));
        head = motion::pressable(t, focus::ring(t, head));
    } else {
        head = head.role("text");
    }
    let mut line = col().key(format!("line-{index}")).w_full().child(head);
    if folds && open {
        line = line.child(motion::still(
            col()
                .key("tools-list")
                .w_full()
                .pl(sp.sm)
                .pb(sp.xs)
                .gap(sp.xs)
                .children(
                    calls
                        .iter()
                        .enumerate()
                        .map(|(at, call)| call_row(t, (locale, size), at, call)),
                ),
        ));
    }
    motion::disclosure(t, line)
}

fn card(t: &Tokens, key: String) -> El {
    let p = &t.phone;
    col()
        .key(key)
        .w_full()
        .padding(t.layout.space.md)
        .gap(t.layout.space.sm)
        .fill(p.grouped_card)
        .border(t.layout.hairline, p.hairline)
        .radius(t.kit.radius.md)
}

const fn strong(t: &Tokens) -> TextStyle {
    TextStyle {
        weight: t.headings.title.weight,
        ..t.kit.ty.body
    }
}

fn step(t: &Tokens, (locale, size): (Locale, SizeClass), at: usize, step: &PlanStep) -> El {
    let p = &t.phone;
    let sp = &t.layout.space;
    let glyph = t.icons.md;
    let (said, ink) = match step.standing {
        StepStanding::Done => (W::StepDone, p.text_tertiary),
        StepStanding::Active => (W::StepActive, p.text),
        StepStanding::Pending => (W::StepPending, p.text_body),
    };
    let tick = match step.standing {
        StepStanding::Done => icon(&kit_glyphs::CHECK, glyph).color(p.signal),
        StepStanding::Active => el()
            .size(glyph, glyph)
            .radius(t.layout.radius_full)
            .border(t.layout.hairline, p.signal)
            .fill(p.selected_row),
        StepStanding::Pending => el()
            .size(glyph, glyph)
            .radius(t.layout.radius_full)
            .border(t.layout.hairline, p.hairline),
    };
    row()
        .key(format!("step-{at}"))
        .w_full()
        .gap(sp.sm)
        .label(said.say(locale, &[("step", step.text.as_str())]))
        .child(
            row()
                .h(t.kit.ty.body.line_height)
                .center_y()
                .a11y_hidden()
                .child(tick),
        )
        .child(
            body(t, size, step.text.clone())
                .color(ink)
                .wrap()
                .shrink()
                .a11y_hidden(),
        )
}

pub(super) fn plan(
    t: &Tokens,
    locale: Locale,
    (index, size): (usize, SizeClass),
    steps: &[PlanStep],
) -> El {
    let p = &t.phone;
    let done = steps
        .iter()
        .filter(|s| s.standing == StepStanding::Done)
        .count();
    let progress = W::PlanProgress.say(
        locale,
        &[
            ("done", done.to_string().as_str()),
            ("total", steps.len().to_string().as_str()),
        ],
    );
    let head = row()
        .key("plan-head")
        .w_full()
        .gap(t.layout.space.xs)
        .center_y()
        .child(
            text(W::Plan.text(locale))
                .font(strong(t))
                .color(p.text_strong)
                .role("heading")
                .level(3),
        )
        .child(el().grow(1.0))
        .child(
            meta(t, size, progress)
                .key("plan-progress")
                .color(p.text_tertiary),
        );
    card(t, format!("line-{index}"))
        .role("group")
        .label(W::Plan.text(locale))
        .child(head)
        .children(
            steps
                .iter()
                .enumerate()
                .map(|(at, each)| step(t, (locale, size), at, each)),
        )
}

// Why: pressable only where the host serves a page for it; otherwise it is
// a card that names what was made.
pub(super) fn artifact<P: ConversationPort + 'static>(
    t: &Tokens,
    locale: Locale,
    (index, size, opens): (usize, SizeClass, bool),
    made: &ArtifactCard,
    send: Dispatch<P>,
) -> El {
    let p = &t.phone;
    let words = col()
        .grow(1.0)
        .shrink()
        .min_w(t.layout.space.none)
        .a11y_hidden()
        .child(
            text(made.title.clone())
                .font(strong(t))
                .color(p.text_strong)
                .truncate(),
        )
        .child(
            meta(t, size, made.kind.clone())
                .color(p.text_tertiary)
                .truncate(),
        );
    let body = row()
        .key("artifact-body")
        .w_full()
        .gap(t.layout.space.sm)
        .center_y()
        .child(
            icon(&kit_glyphs::FILE_TEXT, t.icons.lg)
                .color(p.text_secondary)
                .a11y_hidden(),
        )
        .child(words);
    let base = card(t, format!("line-{index}")).child(body);
    if !opens {
        return base.role("group").label(made.title.clone());
    }
    let id = made.id.clone();
    let pressable = base
        .role("button")
        .label(W::OpenArtifact.say(locale, &[("title", made.title.as_str())]))
        .focusable(true)
        .press_fill(p.pressed)
        .on_press(move |p: &mut P| send(p, I::OpenArtifact(id.clone())));
    motion::pressable(t, focus::ring(t, pressable))
}
