//! The phone as the host of Settings: the choices it keeps (through the
//! client, or in the device's store), the pages it moves between, and a
//! stated refusal for what a phone cannot serve.

use systemprompt_ui_components::theme::BRAND_COLOURS;
use systemprompt_ui_sections::row::RowRef;
use systemprompt_ui_sections::settings::{
    Change, ChoiceTicket, InstanceRow, SettingsAnswer, SettingsAsked, SettingsCapability,
    SettingsIntent, SettingsPort, SettingsProblem, SettingsRequest, SettingsSection, SettingsState,
    answer, dispatch,
};

use super::settings::word;
use super::settings_facts::withheld;
use super::{Intent, PhoneState};
use crate::route::Screen;

impl PhoneState {
    // Why: a choice the device keeps is settled at once; one the client
    // saves waits for its preferences to answer; anything else is refused
    // with the capability the phone lacks named.
    fn keep(&mut self, ticket: ChoiceTicket, change: Change) {
        let kept = match &change {
            Change::Scheme(scheme) => {
                self.send(Intent::SetTheme(word(*scheme)));
                self.settings.waiting.push((ticket, change));
                return;
            },
            Change::Push(on) => {
                self.send(Intent::SetNotifications(*on));
                self.settings.waiting.push((ticket, change));
                return;
            },
            Change::Theme(id) => {
                let before = self.settings.look.theme.take();
                self.settings.look.theme =
                    Some(id.0.clone()).filter(|id| id.as_str() != BRAND_COLOURS);
                let applied = self.apply_look();
                if !applied {
                    self.settings.look.theme = before;
                }
                applied && self.keep_look()
            },
            Change::Text(step) => {
                self.settings.look.text = *step;
                self.apply_look() && self.keep_look()
            },
            Change::Motion(motion) => {
                self.settings.look.motion = *motion;
                self.keep_look()
            },
            Change::Language(locale) => {
                self.locale = *locale;
                self.keep_look()
            },
            Change::Model(_) | Change::Agent(_) | Change::Category(..) | Change::Approval(_) => {
                let problem = withheld(change.capability());
                return answer(self, SettingsAnswer::Unkept { ticket, problem });
            },
        };
        let heard = if kept {
            SettingsAnswer::Kept(ticket)
        } else {
            let problem = SettingsProblem::Device;
            SettingsAnswer::Unkept { ticket, problem }
        };
        answer(self, heard);
    }

    fn settle_waiting(&mut self) {
        let p = &self.preferences;
        let (theme, on, failed) = (p.theme, p.notifications, p.save_failed);
        let waiting = std::mem::take(&mut self.settings.waiting);
        for (ticket, change) in waiting {
            let saved = match &change {
                Change::Scheme(scheme) => word(*scheme) == theme,
                Change::Push(wanted) => *wanted == on,
                _ => true,
            };
            if saved {
                answer(self, SettingsAnswer::Kept(ticket));
            } else if failed {
                let problem = SettingsProblem::NotKept;
                answer(self, SettingsAnswer::Unkept { ticket, problem });
            } else {
                self.settings.waiting.push((ticket, change));
            }
        }
    }

    // Why: every page's facts are what the phone holds now, so they are
    // read again whenever that may have changed. A page with a choice still
    // being saved keeps the choice as drawn until it settles.
    pub fn refresh_settings(&mut self) {
        self.settle_waiting();
        self.settings.page.locale = self.locale;
        let saving = !self.settings.page.pending.is_empty();
        for section in self.settings.page.sections() {
            let chosen = matches!(
                section,
                SettingsSection::Appearance | SettingsSection::Notifications
            );
            if saving && chosen {
                continue;
            }
            let heard = self.read_settings(section);
            answer(self, heard);
        }
    }

    pub fn settings_intent(&mut self, intent: SettingsIntent) {
        dispatch(self, intent);
    }

    // Why: the route stack says which page is shown; Back, the edge swipe
    // and a link all move it, so the section follows the stack.
    pub(super) fn follow_settings_route(&mut self) {
        self.settings.page.open = match self.routes.top() {
            Screen::Setting(section) => Some(*section),
            _ => None,
        };
    }

    fn refuse(&mut self, asked: SettingsAsked, capability: SettingsCapability) {
        let problem = withheld(capability);
        answer(self, SettingsAnswer::Refused { asked, problem });
    }
}

impl SettingsPort for PhoneState {
    fn settings(&mut self) -> &mut SettingsState {
        &mut self.settings.page
    }

    fn request(&mut self, request: SettingsRequest) {
        match request {
            SettingsRequest::Read(section) => {
                let heard = self.read_settings(section);
                answer(self, heard);
            },
            SettingsRequest::Show(Some(section)) => {
                if *self.routes.top() != Screen::Setting(section) {
                    self.routes.push(Screen::Setting(section));
                }
            },
            SettingsRequest::Show(None) | SettingsRequest::Leave => {
                self.routes.back();
                self.follow_settings_route();
            },
            SettingsRequest::Keep { ticket, change } => self.keep(ticket, change),
            SettingsRequest::Instances => {
                let account = self.account();
                let only = InstanceRow {
                    id: RowRef(account.address.clone()),
                    name: account.instance,
                    address: account.address,
                    active: true,
                };
                answer(self, SettingsAnswer::Instances(vec![only]));
            },
            SettingsRequest::Discover(_) => {
                self.refuse(SettingsAsked::Discover, SettingsCapability::AddInstance);
            },
            SettingsRequest::Switch(_) => {
                self.refuse(SettingsAsked::Switch, SettingsCapability::Instances);
            },
            SettingsRequest::SignOut => self.send(Intent::SignOut),
            SettingsRequest::AllowPush => self.platform.request_push_permission(),
            SettingsRequest::NotificationSettings => self.platform.open_notification_settings(),
            SettingsRequest::Copy(text) => {
                if self.platform.copy_text(&text) {
                    answer(self, SettingsAnswer::Copied);
                } else {
                    self.refuse(SettingsAsked::Copy, SettingsCapability::Clipboard);
                }
            },
            SettingsRequest::Licences => {
                self.refuse(SettingsAsked::Licences, SettingsCapability::Licences);
            },
            SettingsRequest::Store => {
                self.refuse(SettingsAsked::Store, SettingsCapability::Store);
            },
        }
    }
}
