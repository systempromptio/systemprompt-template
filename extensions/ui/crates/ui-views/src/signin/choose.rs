//! After sign-in: the instance this workspace works with, each offered with
//! what it syncs, then the first sync's progress counted as it lands.

use super::strings::SignInWords as W;
use systemprompt_ui_components::button::{ButtonKind, ButtonProps, fit};
use systemprompt_ui_components::indicators::ProgressBar;
use systemprompt_ui_components::list_row::ListRow;
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col};

use super::steps::{Step, StepCx, button, words};
use super::{ChoosableInstance, SignInIntent, strings};
use crate::governance::touch_height;
use crate::transcript::RowRef;

fn rows<S: 'static>(
    c: StepCx<'_, S>,
    instances: &[ChoosableInstance],
    selected: Option<&RowRef>,
) -> El {
    let (t, size, send) = (c.t, c.size, c.send);
    let rows = instances.iter().map(|i| {
        let id = i.id.clone();
        let counts = strings::counts(c.locale, i.skills, i.agents, i.servers);
        ListRow::new(format!("choose-{}", i.id.as_str()), i.name.clone())
            .subtitle(i.host.clone())
            .meta(counts)
            .selected(selected == Some(&i.id))
            .size_class(size)
            .on_press(move |state: &mut S| send(state, SignInIntent::ChooseInstance(id.clone())))
            .build(t)
            .min_h(touch_height(t, size))
            .w_full()
    });
    col()
        .key("choose-instances")
        .role("listbox")
        .label(W::ChooseList.text(c.locale))
        .w_full()
        .gap(t.layout.space.xxs)
        .focus_group()
        .children(rows)
}

pub(super) fn choose<S: 'static>(
    c: StepCx<'_, S>,
    instances: &[ChoosableInstance],
    selected: Option<&RowRef>,
) -> Step {
    let (t, size, send) = (c.t, c.size, c.send);
    // Why: Finish needs a chosen row; with none it waits disabled rather
    // than guess.
    let finish = fit(
        size,
        ButtonProps::new("finish", W::Finish.text(c.locale))
            .kind(ButtonKind::Primary)
            .default_action()
            .disabled(selected.is_none())
            .view(t, move |state: &mut S| send(state, SignInIntent::Finish))
            .min_h(touch_height(t, size)),
    );
    Step {
        heading: W::Choose.text(c.locale).to_owned(),
        body: vec![
            words(t, size, "step-body", W::ChooseBody.text(c.locale)),
            rows(c, instances, selected),
        ],
        actions: vec![
            finish,
            button(
                c,
                "back",
                W::Back.text(c.locale),
                ButtonKind::Ghost,
                SignInIntent::Back,
            ),
        ],
    }
}

pub(super) fn finalizing<S>(c: StepCx<'_, S>, synced: u16, total: u16) -> Step {
    let (t, size) = (c.t, c.size);
    let label = W::Finalizing.text(c.locale);
    let said = strings::finalizing(c.locale, synced, total);
    let bar = ProgressBar::new("finalizing-progress").label(label.to_owned());
    // Why: an unknown total keeps the bar moving rather than stuck at nought.
    let bar = if total == 0 {
        bar
    } else {
        bar.fraction(f32::from(synced.min(total)) / f32::from(total))
    };
    Step {
        heading: label.to_owned(),
        body: vec![
            col()
                .key("finalizing")
                .role("status")
                .label(said.clone())
                .live_region(LiveRegion::Polite)
                .w_full()
                .gap(t.layout.space.xs)
                .child(words(t, size, "step-body", said))
                .child(bar.build(t)),
        ],
        actions: Vec::new(),
    }
}
