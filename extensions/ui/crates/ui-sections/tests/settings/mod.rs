// Settings' reducer under a recording port: every request the section
// hands its host is kept in order, and nothing is carried out.

mod answers;
mod intents;
mod words;

use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_sections::row::RowRef;
use systemprompt_ui_sections::settings::{
    AboutFacts, AccountFacts, Device, InstanceRow, Look, PendingChoice, PushFacts, PushPermission,
    SettingsAnswer, SettingsCapability, SettingsIntent, SettingsPort, SettingsProblem,
    SettingsRequest, SettingsState, SyncState, answer, dispatch, enter,
};

#[derive(Debug, Default)]
pub(crate) struct Fake {
    pub state: SettingsState,
    pub asked: Vec<SettingsRequest>,
    // A host that cannot keep any choice, and says so from inside the request.
    pub withholds: bool,
}

impl SettingsPort for Fake {
    fn settings(&mut self) -> &mut SettingsState {
        &mut self.state
    }

    fn request(&mut self, request: SettingsRequest) {
        let refusal = match &request {
            SettingsRequest::Keep { ticket, change } if self.withholds => Some((
                *ticket,
                SettingsProblem::Withheld {
                    capability: change.capability(),
                },
            )),
            _ => None,
        };
        self.asked.push(request);
        if let Some((ticket, problem)) = refusal {
            answer(self, SettingsAnswer::Unkept { ticket, problem });
        }
    }
}

impl Fake {
    // A phone whose device pages have been read.
    pub(crate) fn phone() -> Self {
        let mut fake = Self {
            state: SettingsState::on(Device::PHONE),
            ..Self::default()
        };
        enter(&mut fake, Locale::En);
        fake.asked.clear();
        fake.hear(SettingsAnswer::Account(account()));
        fake.hear(SettingsAnswer::Look(Look::default()));
        fake.hear(SettingsAnswer::Push(PushFacts {
            permission: PushPermission::Granted,
            on: true,
            categories: Vec::new(),
        }));
        fake.hear(SettingsAnswer::About(AboutFacts {
            version: "0.87.0".to_owned(),
            build: "ios 70".to_owned(),
            core: "0.87.0".to_owned(),
        }));
        fake
    }

    pub(crate) fn press(&mut self, intent: SettingsIntent) -> Vec<SettingsRequest> {
        dispatch(self, intent);
        std::mem::take(&mut self.asked)
    }

    pub(crate) fn hear(&mut self, heard: SettingsAnswer) -> Vec<SettingsRequest> {
        answer(self, heard);
        std::mem::take(&mut self.asked)
    }
}

pub(crate) const NOTHING: [SettingsRequest; 0] = [];
pub(crate) const UNSETTLED: [PendingChoice; 0] = [];

pub(crate) fn at(id: &str) -> RowRef {
    RowRef(id.to_owned())
}

pub(crate) fn account() -> AccountFacts {
    AccountFacts {
        user: Some("Ada".to_owned()),
        organisation: None,
        instance: "Acme".to_owned(),
        address: "acme.example".to_owned(),
        sync: SyncState::Synced,
    }
}

pub(crate) fn instance(id: &str, active: bool) -> InstanceRow {
    InstanceRow {
        id: at(id),
        name: id.to_owned(),
        address: format!("{id}.example"),
        active,
    }
}

pub(crate) const fn withheld(capability: SettingsCapability) -> SettingsProblem {
    SettingsProblem::Withheld { capability }
}
