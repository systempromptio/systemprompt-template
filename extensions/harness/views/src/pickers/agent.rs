//! The agent picker: the project's primary agents with their descriptions, plus
//! the project default.

use gpui_kit::{App, Context, Entity, IntoElement, Render, SharedString, Subscription, Window};

use crate::app::Services;
use crate::pickers::popup::{self, EmptyCopy, PickerHost, PickerIds, PickerPopup, TriggerCopy};
use crate::pickers::state::{self, Choice};
use crate::state::{AppEvent, AppState};
use crate::strings::pickers as text;

const IDS: PickerIds = PickerIds {
    popover: "agent-picker",
    trigger: "agent-picker-trigger",
    list: "agent-picker-list",
    row: "agent-option",
};

pub(crate) struct AgentPicker {
    app: Entity<AppState>,
    _services: Services,
    popup: PickerPopup,
    _observation: Subscription,
}

impl std::fmt::Debug for AgentPicker {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AgentPicker")
            .field("popup", &self.popup)
            .finish_non_exhaustive()
    }
}

impl AgentPicker {
    pub(crate) fn new(
        app: Entity<AppState>,
        services: Services,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let observation = cx.observe(&app, |_, _, cx| cx.notify());
        let popup = PickerPopup::new(IDS, text::SEARCH_AGENTS, window, cx);
        Self {
            app,
            _services: services,
            popup,
            _observation: observation,
        }
    }

    pub(crate) fn open(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.options("", cx).is_empty() {
            return false;
        }
        popup::set_open(self, true, window, cx);
        true
    }

    pub(crate) fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        popup::set_open(self, false, window, cx);
    }
}

impl PickerHost for AgentPicker {
    fn popup(&self) -> &PickerPopup {
        &self.popup
    }

    fn popup_mut(&mut self) -> &mut PickerPopup {
        &mut self.popup
    }

    fn options(&self, query: &str, cx: &App) -> Vec<Choice> {
        let state = self.app.read(cx);
        let agents: Vec<(&str, Option<&str>)> = state
            .agents
            .iter()
            .map(|agent| (agent.name.as_str(), agent.description.as_deref()))
            .collect();
        state::agent_choices(&agents, state.agent.as_deref(), query)
    }

    fn choose(&mut self, value: Option<String>, cx: &mut Context<Self>) {
        self.app.update(cx, |app, cx| {
            app.set_agent(value, cx);
            cx.emit(AppEvent::FocusComposer);
        });
    }
}

impl Render for AgentPicker {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.app.read(cx);
        let label = SharedString::from(state::agent_label(state.agent.as_deref()));
        let empty = if state.agents.is_empty() {
            EmptyCopy {
                title: SharedString::new_static(text::NO_AGENTS_TITLE),
                body: Some(SharedString::new_static(text::NO_AGENTS_BODY)),
            }
        } else {
            EmptyCopy {
                title: SharedString::new_static(text::NO_MATCHES),
                body: None,
            }
        };
        let trigger = TriggerCopy {
            label,
            tooltip: text::AGENT_TOOLTIP,
        };
        popup::render(&*self, trigger, &empty, cx)
    }
}
