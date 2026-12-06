//! The people a share search found, as the invite field offers them.

use systemprompt_ui_views::components::mention_field::Person;

use super::super::super::super::LiveApp;

// Why: the people a share search found, as the invite field offers them.
#[must_use]
pub(crate) fn found(app: &LiveApp) -> Vec<Person> {
    app.drive
        .actions
        .found
        .iter()
        .map(|p| Person {
            id: p.user_id.to_string(),
            name: p.name.clone().unwrap_or_else(|| p.user_id.to_string()),
        })
        .collect()
}
