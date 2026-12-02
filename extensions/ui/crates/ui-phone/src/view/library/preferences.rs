//! Settings on the phone: the shared Settings pages every host draws (the
//! list of pages, then each page's cards and rows), fed from the phone's
//! state. Each page is pushed on the phone's own stack, so it slides in,
//! comes back with the edge swipe and the system Back, and its title sits
//! in the phone's header. The phone offers the account, the colour scheme,
//! its notification switch and about; signing out asks once.

use systemprompt_screens::governance::{Ago, InstanceName, SyncLine};
use systemprompt_ui_components::notice::{Callout, CalloutTone};
use systemprompt_ui_components::theme::rune::El;
use systemprompt_ui_views::components::theme::Embedded;
use systemprompt_ui_views::governance::{GovernanceIntent, LiveLine, PageLoad, PolicySource};
use systemprompt_ui_views::settings::{
    AboutFacts, AccountFacts, Notifications, SettingsCatalog, SettingsExtras, SettingsHost,
    SettingsIntent, SettingsModel, SettingsOffers, SettingsSection, ThemeChoice, settings_list,
    settings_section,
};

use super::super::Ctx;
use super::super::states::grouped_page;
use crate::model::{Connection, ListPhase, ThemeWord};
use crate::route::Screen;
use crate::state::{Intent, PhoneState};

const SECTIONS: [SettingsSection; 4] = [
    SettingsSection::Account,
    SettingsSection::Appearance,
    SettingsSection::Notifications,
    SettingsSection::About,
];

const OFFERS: SettingsOffers<'static> = SettingsOffers {
    sections: &SECTIONS,
    brand: false,
};

const fn choice(theme: ThemeWord) -> ThemeChoice {
    match theme {
        ThemeWord::System => ThemeChoice::System,
        ThemeWord::Light => ThemeChoice::Light,
        ThemeWord::Dark => ThemeChoice::Dark,
    }
}

const fn word(choice: ThemeChoice) -> ThemeWord {
    match choice {
        ThemeChoice::System => ThemeWord::System,
        ThemeChoice::Light => ThemeWord::Light,
        ThemeChoice::Dark => ThemeWord::Dark,
    }
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "the views' Dispatch fn pointer hands the intent over by value"
)]
fn apply(s: &mut PhoneState, intent: SettingsIntent) {
    match intent {
        SettingsIntent::OpenSection(section) => s.routes.push(Screen::Setting(section)),
        SettingsIntent::Back => {
            s.back();
        },
        // Why: the phone keeps one instance; switching is signing out and
        // signing in to another, so both ask the same one question.
        SettingsIntent::SignOut | SettingsIntent::SwitchInstance => s.sign_out(),
        SettingsIntent::SetTheme(theme) => s.set_theme(word(theme)),
        _ => {},
    }
}

fn governance(_: &mut PhoneState, _: GovernanceIntent) {}

fn notify(s: &mut PhoneState, on: bool) {
    s.send(Intent::SetNotifications(on));
}

const HOST: SettingsHost<PhoneState> = SettingsHost {
    send: apply,
    governance,
    permission: |s| &mut s.settings.draft.permission,
    pattern: |s| &mut s.settings.draft.pattern,
    search: |s| &mut s.settings.search,
};

const fn sync(connection: &Connection) -> SyncLine {
    match connection {
        Connection::Online => SyncLine::Synced { ago: Ago::JustNow },
        Connection::Reconnecting { .. } => SyncLine::Syncing,
        Connection::Offline | Connection::Stale { .. } => SyncLine::Waiting,
    }
}

fn confirm(c: &Ctx<'_>, s: &PhoneState) -> Option<El> {
    let model = &s.preferences;
    (s.confirm_sign_out && !model.signing_out).then(|| {
        Callout::new(
            "sign-out-confirm",
            CalloutTone::Warning,
            format!("Sign out of {}?", model.instance),
            "This phone forgets the sign-in; you sign in again to use the instance.",
        )
        .next_step("Press Sign out again to sign out, or Back to stay signed in.")
        .size_class(c.size)
        .build(c.t)
    })
}

pub(crate) fn preferences(c: &Ctx<'_>, s: &PhoneState) -> El {
    let mut children: Vec<El> = confirm(c, s).into_iter().collect();
    children.push(settings_list(c.t, &OFFERS, HOST));
    grouped_page(c, s, "preferences", "Settings", children)
}

pub(crate) fn setting(c: &Ctx<'_>, s: &PhoneState, section: SettingsSection) -> El {
    let p = &s.preferences;
    let instance = s.instance.clone().unwrap_or_else(|| p.instance.clone());
    let account = AccountFacts {
        line: LiveLine {
            locale: s.locale,
            instance: InstanceName::Host(instance.clone()),
            sync: sync(&s.connection),
            policy: PolicySource::Instance,
            scope: String::new(),
            last: None,
        },
        host: instance,
        user: s.user.clone(),
        organisation: None,
    };
    let about = AboutFacts {
        version: p.version.clone(),
        build: p.build.clone(),
        core: p.core_version.clone(),
    };
    let catalog = SettingsCatalog::default();
    let model = SettingsModel {
        offers: OFFERS,
        section: Some(section),
        load: if p.phase == ListPhase::Loading {
            PageLoad::Loading
        } else {
            PageLoad::Ready
        },
        account: &account,
        models: &[],
        default_model: None,
        rules: &[],
        catalog: &catalog,
        draft: &s.settings.draft,
        theme: choice(p.theme),
        brand: Embedded::Systemprompt,
        about: &about,
        search: &s.settings.search,
        saves: &s.settings.saves,
        reduced_motion: c.reduced,
    };
    let extras = SettingsExtras {
        notifications: Some(Notifications {
            on: p.notifications,
            set: notify,
        }),
        locale: s.locale,
        ..SettingsExtras::default()
    };
    let mut children: Vec<El> = confirm(c, s).into_iter().collect();
    children.push(settings_section(c.t, &model, c.size, HOST, &extras));
    grouped_page(c, s, "setting", section.title(), children)
}
