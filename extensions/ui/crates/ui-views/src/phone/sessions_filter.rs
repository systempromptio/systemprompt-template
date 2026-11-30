//! The drawer list's filter: the run list's states and modes as chips
//! that toggle it, and the way to start a run, under the drawer's search
//! slot; none while runs are not admitted.

use systemprompt_mobile::{ExecutionMode, SessionState};
use systemprompt_ui_components::chip::{Chip, ChipSize};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, row};

use super::runs::RunsAsk;
use super::runs_model::{mode_words, state_words};
use super::{PhoneShell, Route, runs_flow};

const START: &str = "Start a run";
const STATES: [SessionState; 4] = [
    SessionState::Running,
    SessionState::AwaitingApproval,
    SessionState::Failed,
    SessionState::Completed,
];

fn toggle(shell: &mut PhoneShell, state: Option<SessionState>, mode: Option<ExecutionMode>) {
    let Some(list) = shell.runs.list.as_ref() else {
        return;
    };
    let mut states = list.filter.states.clone();
    let mut modes = list.filter.modes.clone();
    if let Some(state) = state {
        flip(&mut states, state);
    }
    if let Some(mode) = mode {
        flip(&mut modes, mode);
    }
    runs_flow::ask(shell, RunsAsk::Filter { states, modes });
}

fn flip<T: PartialEq>(held: &mut Vec<T>, value: T) {
    match held.iter().position(|v| *v == value) {
        Some(at) => {
            held.remove(at);
        },
        None => held.push(value),
    }
}

#[must_use]
pub fn filter(t: &Tokens, shell: &PhoneShell, size: SizeClass) -> Option<El> {
    let list = shell.runs.list.as_ref()?;
    let chip = |key: String, words: &str, on: bool| {
        Chip::new(key, words.to_owned())
            .size(ChipSize::Md)
            .size_class(size)
            .selected(on)
    };
    let states = STATES.iter().map(|state| {
        let state = *state;
        chip(
            format!("filter-state-{state:?}"),
            state_words(state),
            list.filter.states.contains(&state),
        )
        .on_press(move |s: &mut PhoneShell| toggle(s, Some(state), None))
        .build(t)
    });
    let modes = ExecutionMode::ALL.iter().map(|mode| {
        let mode = *mode;
        chip(
            format!("filter-mode-{mode:?}"),
            mode_words(mode),
            list.filter.modes.contains(&mode),
        )
        .on_press(move |s: &mut PhoneShell| toggle(s, None, Some(mode)))
        .build(t)
    });
    let start = chip("start-run".to_owned(), START, false)
        .on_press(|s: &mut PhoneShell| s.open(Route::root(super::runs::ID)))
        .build(t);
    Some(
        row()
            .key("session-filter")
            .role("group")
            .w_full()
            .gap(t.layout.space.xxs)
            .flex_wrap()
            .child(start)
            .children(states)
            .children(modes),
    )
}
