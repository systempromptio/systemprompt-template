//! The facts each Settings page reads on the phone, from what the phone
//! already holds: the session, the core's preferences, the look the device
//! keeps and what the device says about notifications. What a phone is not
//! told is answered as withheld.

use systemprompt_ui_components::theme::{BRAND_COLOURS, colour_themes};
use systemprompt_ui_sections::row::RowRef;
use systemprompt_ui_sections::settings::{
    AboutFacts, AccountFacts, AgentCatalogue, AgentRow, ColourThemeRow, Look, PolicyFacts,
    PolicySource, PushFacts, PushPermission, SettingsAnswer, SettingsAsked, SettingsCapability,
    SettingsProblem, SettingsSection, SyncState, UpdateFacts, UpdateState,
};

use super::PhoneState;
use super::settings::choice;
use crate::live::device::INSTANCE_KEY;
use crate::model::Connection;
use crate::platform::PushPermission as DevicePermission;

pub(super) const fn withheld(capability: SettingsCapability) -> SettingsProblem {
    SettingsProblem::Withheld { capability }
}

const fn unread(section: SettingsSection, capability: SettingsCapability) -> SettingsAnswer {
    SettingsAnswer::Refused {
        asked: SettingsAsked::Read(section),
        problem: withheld(capability),
    }
}

const fn sync(connection: &Connection) -> SyncState {
    match connection {
        Connection::Online => SyncState::Synced,
        Connection::Reconnecting { .. } => SyncState::Syncing,
        Connection::Stale { .. } => SyncState::Waiting,
        Connection::Offline => SyncState::Offline,
    }
}

const fn permission(permission: Option<DevicePermission>) -> PushPermission {
    match permission {
        None => PushPermission::Unknown,
        Some(DevicePermission::NotAsked) => PushPermission::NotAsked,
        Some(DevicePermission::Granted) => PushPermission::Granted,
        Some(DevicePermission::Denied) => PushPermission::Denied,
    }
}

impl PhoneState {
    fn instance_name(&self) -> String {
        self.instance
            .clone()
            .unwrap_or_else(|| self.preferences.instance.clone())
    }

    pub(super) fn account(&self) -> AccountFacts {
        let instance = self.instance_name();
        AccountFacts {
            user: self.user.clone(),
            organisation: None,
            address: self
                .platform
                .read_kept(INSTANCE_KEY)
                .unwrap_or_else(|| instance.clone()),
            instance,
            sync: sync(&self.connection),
        }
    }

    fn look(&self) -> Look {
        let kept = &self.settings.look;
        Look {
            scheme: choice(self.preferences.theme),
            theme: RowRef(
                kept.theme
                    .clone()
                    .unwrap_or_else(|| BRAND_COLOURS.to_owned()),
            ),
            themes: colour_themes()
                .iter()
                .map(|theme| ColourThemeRow {
                    id: RowRef(theme.id.to_owned()),
                    name: theme.name.to_owned(),
                })
                .collect(),
            text: kept.text,
            motion: kept.motion,
            language: self.locale,
        }
    }

    // Why: the phone keeps one instance and is told neither the models, the
    // servers nor which build is newest, so those pages say what is withheld
    // instead of drawing a guess.
    pub(super) fn read_settings(&self, section: SettingsSection) -> SettingsAnswer {
        let p = &self.preferences;
        match section {
            SettingsSection::Account => SettingsAnswer::Account(self.account()),
            SettingsSection::Models => unread(section, SettingsCapability::Models),
            SettingsSection::Agents => SettingsAnswer::Agents(AgentCatalogue {
                rows: self
                    .conversation
                    .agents
                    .iter()
                    .map(|agent| AgentRow {
                        id: RowRef(agent.name.clone()),
                        name: agent.name.clone(),
                        about: Some(agent.description.clone()).filter(|about| !about.is_empty()),
                    })
                    .collect(),
                default: None,
            }),
            SettingsSection::Servers => unread(section, SettingsCapability::Servers),
            SettingsSection::Permissions => SettingsAnswer::Policy(PolicyFacts {
                source: PolicySource::Instance,
                by: self.instance_name(),
                approval: None,
                rules: None,
            }),
            SettingsSection::Appearance => SettingsAnswer::Look(self.look()),
            SettingsSection::Notifications => SettingsAnswer::Push(PushFacts {
                permission: permission(self.push_permission),
                on: p.notifications,
                categories: Vec::new(),
            }),
            SettingsSection::Updates => SettingsAnswer::Update(UpdateFacts {
                version: p.version.clone(),
                build: p.build.clone(),
                state: UpdateState::Unknown,
            }),
            SettingsSection::About => SettingsAnswer::About(AboutFacts {
                version: p.version.clone(),
                build: p.build.clone(),
                core: p.core_version.clone(),
            }),
            SettingsSection::Shortcuts => SettingsAnswer::Refused {
                asked: SettingsAsked::Read(section),
                problem: SettingsProblem::Unread,
            },
        }
    }
}
