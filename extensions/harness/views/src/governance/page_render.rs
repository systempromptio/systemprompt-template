//! The Governance settings page drawn from its model.

use super::page::{GovernancePage, PAGE_WIDTH};
use crate::governance::feeds::{self};
use crate::governance::heartbeat::heartbeat_line;
use systemprompt_harness::client::screen::governance::{Inputs, instances};

use crate::governance::{page_sections, page_view};
use crate::strings::governance as text;
use chrono::Utc;
use gpui_kit::{
    Context, InteractiveElement as _, IntoElement, ParentElement as _, Render,
    StatefulInteractiveElement as _, Styled as _, Window, div, px,
};
use systemprompt_harness_shared::theme::space;

impl Render for GovernancePage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let accounts = self.app.read(cx).accounts.clone();
        let inputs = Inputs {
            accounts: &accounts,
            sync: self.sync.as_ref(),
            last_synced: self.last_synced.as_ref(),
            now: Utc::now(),
        };
        let rows = instances(inputs);
        let active = rows
            .iter()
            .find(|row| row.active && row.signed_in)
            .map(|row| (text::instance_name(&row.name), row.sync.failure().is_some()));
        let verdict = page_sections::VerdictState {
            enabled: self
                .services
                .settings()
                .read(|settings| settings.verdict_enabled),
            available: feeds::governance(&self.services).is_some(),
            governed: self.held.as_ref().map(|held| held.governed),
        };
        let heartbeat = heartbeat_line(self.heartbeat.as_ref(), active.is_some());
        div()
            .id("governance-page")
            .size_full()
            .overflow_y_scroll()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(space::XL)
                    .w_full()
                    .max_w(px(PAGE_WIDTH))
                    .p(space::XL)
                    .child(page_sections::header(
                        self.services.identity().governance_label(),
                        cx,
                    ))
                    .children((!accounts.secure_storage).then(page_sections::insecure_banner))
                    .child(page_view::instance_list(&rows, cx))
                    .children(active.map(|(name, sync_failed)| {
                        page_sections::synced(&name, self.held.as_ref(), sync_failed, cx)
                    }))
                    .child(page_sections::verdict(verdict, cx))
                    .child(page_sections::heartbeat(&heartbeat, cx)),
            )
    }
}
