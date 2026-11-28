//! The model picker: the models the signed-in instance offers, searchable by
//! name, id and wire protocol, each with its protocol family and context size.

use gpui_kit::{App, Context, Entity, IntoElement, Render, SharedString, Subscription, Window};

use crate::app::Services;
use crate::pickers::popup::{self, EmptyCopy, PickerHost, PickerIds, PickerPopup, TriggerCopy};
use crate::pickers::state::{self, Choice};
use crate::state::{AppEvent, AppState};
use crate::strings::pickers as text;

const IDS: PickerIds = PickerIds {
    popover: "model-picker",
    trigger: "model-picker-trigger",
    list: "model-picker-list",
    row: "model-option",
};

pub(crate) struct ModelPicker {
    app: Entity<AppState>,
    _services: Services,
    popup: PickerPopup,
    _observation: Subscription,
}

impl std::fmt::Debug for ModelPicker {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ModelPicker")
            .field("popup", &self.popup)
            .finish_non_exhaustive()
    }
}

impl ModelPicker {
    pub(crate) fn new(
        app: Entity<AppState>,
        services: Services,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let observation = cx.observe(&app, |_, _, cx| cx.notify());
        let popup = PickerPopup::new(IDS, text::SEARCH_MODELS, window, cx);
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

impl PickerHost for ModelPicker {
    fn popup(&self) -> &PickerPopup {
        &self.popup
    }

    fn popup_mut(&mut self) -> &mut PickerPopup {
        &mut self.popup
    }

    fn options(&self, query: &str, cx: &App) -> Vec<Choice> {
        let state = self.app.read(cx);
        state::model_choices(&state.models, state.model.as_deref(), query)
    }

    fn choose(&mut self, value: Option<String>, cx: &mut Context<Self>) {
        self.app.update(cx, |app, cx| {
            app.set_model(value, cx);
            cx.emit(AppEvent::FocusComposer);
        });
    }
}

impl Render for ModelPicker {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.app.read(cx);
        let label = state.current_model().map_or_else(
            || SharedString::new_static(text::NO_MODEL),
            |model| SharedString::from(model.name.clone()),
        );
        let empty = if state.models.is_empty() {
            EmptyCopy {
                title: SharedString::new_static(text::NO_MODELS_TITLE),
                body: Some(SharedString::new_static(text::NO_MODELS_BODY)),
            }
        } else {
            EmptyCopy {
                title: SharedString::new_static(text::NO_MATCHES),
                body: None,
            }
        };
        let trigger = TriggerCopy {
            label,
            tooltip: text::MODEL_TOOLTIP,
        };
        popup::render(&*self, trigger, &empty, cx)
    }
}
