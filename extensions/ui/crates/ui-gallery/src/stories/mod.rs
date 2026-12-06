//! The story registry, one module per family of components.

use std::sync::OnceLock;

use crate::story::Story;

// Why: every story is a literal with tabs at 0 but the few that need real
// focus; the macro keeps the hundred-odd entries to the fields that differ.
macro_rules! story {
    ($id:literal, $title:literal, $subject:literal, $purpose:literal, $view:expr) => {
        story!($id, $title, $subject, $purpose, 0, $view)
    };
    ($id:literal, $title:literal, $subject:literal, $purpose:literal, diff $diff:expr) => {
        $crate::story::Story {
            diff: Some($diff),
            ..story!($id, $title, $subject, $purpose, 0, |t, g| {
                $crate::stories::rich::diff(t, g)
            })
        }
    };
    ($id:literal, $title:literal, $subject:literal, $purpose:literal, $tabs:literal, $view:expr) => {
        $crate::story::Story {
            id: $id,
            title: $title,
            subject: $subject,
            purpose: $purpose,
            tabs: $tabs,
            view: $view,
            diff: None,
            size: systemprompt_ui_components::size_class::SizeClass::Regular,
        }
    };
}

// Why: a story drawn at Compact, which the tour captures in the compact
// viewport and judges as touch.
macro_rules! compact_story {
    ($id:literal, $title:literal, $subject:literal, $purpose:literal, $view:expr) => {
        $crate::story::Story {
            size: systemprompt_ui_components::size_class::SizeClass::Compact,
            ..story!($id, $title, $subject, $purpose, 0, $view)
        }
    };
}

mod artifact_kit;
mod artifacts;
mod choices;
mod controls;
mod dock_frame;
mod dynwork_fields;
mod dynwork_panes;
mod dynwork_text;
mod dynwork_time;
mod feedback;
mod fields;
mod file_table;
mod fluent_effects;
mod fluent_motion;
mod grammar;
mod graph;
mod inline_artifacts;
mod inline_artifacts_data;
mod inline_artifacts_edit;
mod inline_artifacts_live;
pub(crate) mod kit;
mod kit_rows;
mod marks;
mod overlays;
mod page;
mod page_fit;
mod page_states;
mod pane_fit;
pub(crate) mod port;
pub(crate) mod rich;
mod states;
mod surfaces;
mod workspace_chrome;

pub fn all() -> &'static [Story] {
    static ALL: OnceLock<Vec<Story>> = OnceLock::new();
    ALL.get_or_init(|| {
        [
            controls::STORIES,
            fields::STORIES,
            choices::STORIES,
            feedback::STORIES,
            surfaces::STORIES,
            overlays::STORIES,
            dock_frame::STORIES,
            rich::STORIES,
            kit::STORIES,
            kit_rows::STORIES,
            grammar::STORIES,
            marks::STORIES,
            fluent_motion::STORIES,
            fluent_effects::STORIES,
            artifact_kit::STORIES,
            artifacts::STORIES,
            inline_artifacts::STORIES,
            inline_artifacts_edit::STORIES,
            inline_artifacts_live::STORIES,
            graph::STORIES,
            dynwork_fields::STORIES,
            dynwork_panes::STORIES,
            dynwork_text::STORIES,
            dynwork_time::STORIES,
            page::STORIES,
            page_fit::STORIES,
            page_states::STORIES,
            pane_fit::STORIES,
            states::STORIES,
            file_table::STORIES,
            workspace_chrome::STORIES,
        ]
        .concat()
    })
}
