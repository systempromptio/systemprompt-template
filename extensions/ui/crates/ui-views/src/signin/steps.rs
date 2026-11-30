//! The body of each sign-in step: its heading, what it says and shows, and
//! its actions, primary first. The view places them; the step decides them.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::layout::hairline;
use systemprompt_ui_components::list_row::ListRow;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::surface::{Notch, corners};
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, TextEdit, col, text};

use super::{Dispatch, SignInIntent, SignInModel, SignInProblem, SignInStage, strings};
use crate::governance::touch_height;
use crate::transcript::explain;

pub(super) struct Step {
    pub heading: String,
    pub body: Vec<El>,
    pub actions: Vec<El>,
}

pub(super) fn words(t: &Tokens, key: &str, words: impl Into<String>) -> El {
    text(words.into())
        .key(key.to_owned())
        .font(t.headings.prose)
        .color(t.kit.c.text_muted)
        .wrap()
        .w_full()
}

// Why: what every step builder shares: the tokens, the size class and
// where intents go.
pub(super) struct StepCx<'a, S> {
    pub t: &'a Tokens,
    pub size: SizeClass,
    pub send: Dispatch<S>,
}

impl<S> Clone for StepCx<'_, S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S> Copy for StepCx<'_, S> {}

pub(super) fn button<S: 'static>(
    c: StepCx<'_, S>,
    key: &str,
    label: &str,
    kind: ButtonKind,
    intent: SignInIntent,
) -> El {
    let (t, size, send) = (c.t, c.size, c.send);
    ButtonProps::new(key.to_owned(), label.to_owned())
        .kind(kind)
        .view(t, move |state: &mut S| send(state, intent.clone()))
        .min_h(touch_height(t, size))
        .w_full()
}

fn known<S: 'static>(c: StepCx<'_, S>, model: &SignInModel<'_>) -> Option<El> {
    let (t, size, send) = (c.t, c.size, c.send);
    if model.known.is_empty() {
        return None;
    }
    let rows = model.known.iter().map(|k| {
        let id = k.id.clone();
        ListRow::new(format!("known-{}", k.id.as_str()), k.name.clone())
            .subtitle(k.host.clone())
            .on_press(move |state: &mut S| send(state, SignInIntent::ChooseInstance(id.clone())))
            .build(t)
            .min_h(touch_height(t, size))
    });
    Some(
        col()
            .key("known-instances")
            .role("listbox")
            .label(strings::KNOWN)
            .w_full()
            .gap(t.layout.space.xxs)
            .child(words(t, "known-title", strings::KNOWN))
            .children(rows),
    )
}

fn instance<S: 'static>(
    c: StepCx<'_, S>,
    model: &SignInModel<'_>,
    address: fn(&mut S) -> &mut TextEdit,
    checking: bool,
    problem: Option<super::AddressProblem>,
) -> Step {
    let (t, size, send) = (c.t, c.size, c.send);
    let field = TextFieldProps::new("address", strings::ADDRESS)
        .placeholder(strings::ADDRESS_HINT)
        .error(problem.map(|p| strings::address_problem(p).to_owned()))
        .disabled(checking)
        .view(t, model.address, address);
    let mut body = vec![words(t, "step-body", strings::INSTANCE_BODY), field];
    body.extend(known(c, model));
    let primary = ButtonProps::new(
        "submit-address",
        if checking {
            strings::CHECKING
        } else {
            strings::CONTINUE
        },
    )
    .kind(ButtonKind::Primary)
    .busy(checking)
    .disabled(checking)
    .view(t, move |state: &mut S| {
        send(state, SignInIntent::SubmitAddress)
    })
    .min_h(touch_height(t, size))
    .w_full();
    Step {
        heading: strings::INSTANCE.to_owned(),
        body,
        actions: vec![
            primary,
            button(
                c,
                "back",
                strings::BACK,
                ButtonKind::Ghost,
                SignInIntent::Back,
            ),
        ],
    }
}

fn problem<S: 'static>(c: StepCx<'_, S>, problem: &SignInProblem) -> Step {
    let t = c.t;
    let (title, cause, next) = strings::problem(problem);
    // Why: a failure sits on the warning tone's tint, so it reads as a stop
    // at a glance before a word is read.
    let tone = Tone::Warning.colors(t);
    let body = col()
        .key("problem")
        .role("alert")
        .label(title)
        .live_region(LiveRegion::Assertive)
        .w_full()
        .padding(t.layout.space.md)
        .fill(tone.bg)
        .border(hairline(t), tone.border)
        .corners(corners(&t.kit, Notch::Small))
        .child(words(t, "step-body", explain(cause, next)).color(t.kit.c.text_base));
    Step {
        heading: title.to_owned(),
        body: vec![body],
        actions: vec![
            button(
                c,
                "retry",
                strings::RETRY,
                ButtonKind::Primary,
                SignInIntent::Retry,
            ),
            button(
                c,
                "other-instance",
                strings::OTHER,
                ButtonKind::Ghost,
                SignInIntent::Back,
            ),
        ],
    }
}

pub(super) fn step<S: 'static>(
    t: &Tokens,
    model: &SignInModel<'_>,
    address: fn(&mut S) -> &mut TextEdit,
    size: SizeClass,
    send: Dispatch<S>,
) -> Step {
    let c = StepCx { t, size, send };
    match &model.stage {
        SignInStage::Welcome => Step {
            heading: strings::WELCOME.to_owned(),
            body: vec![words(t, "step-body", strings::WELCOME_BODY)],
            actions: vec![button(
                c,
                "begin",
                strings::BEGIN,
                ButtonKind::Primary,
                SignInIntent::Begin,
            )],
        },
        SignInStage::Instance { checking, problem } => {
            instance(c, model, address, *checking, *problem)
        },
        SignInStage::Browser {
            instance,
            waiting,
            code,
        } => super::browser::browser(c, instance, *waiting, code.as_deref()),
        SignInStage::Success { instance } => Step {
            heading: strings::SUCCESS.to_owned(),
            body: vec![
                words(t, "step-body", strings::success_body(instance))
                    .live_region(LiveRegion::Polite),
            ],
            actions: vec![button(
                c,
                "continue",
                strings::OPEN_APP,
                ButtonKind::Primary,
                SignInIntent::Continue,
            )],
        },
        SignInStage::Problem(p) => problem(c, p),
    }
}
