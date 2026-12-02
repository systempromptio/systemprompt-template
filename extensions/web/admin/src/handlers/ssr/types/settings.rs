//! Template context types for the settings page.

use serde::Serialize;
use systemprompt::identifiers::UserId;

use crate::repositories::users::user_settings::UserSettingsInput;

#[derive(Debug, Clone, Serialize)]
pub(crate) struct SettingsPageData {
    pub page: &'static str,
    pub title: &'static str,
    pub settings: UserSettingsInput,
    pub user_email: String,
    pub user_id: UserId,
    pub username: String,
    pub breadcrumbs: Vec<super::BreadcrumbView>,
}
