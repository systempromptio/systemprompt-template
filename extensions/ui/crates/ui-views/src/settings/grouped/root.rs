//! The list of Settings' pages: who is signed in at the top, then the
//! pages in groups, each row its glyph, its name, the value it holds now
//! and a chevron.

use systemprompt_ui_components::avatar::Avatar;
use systemprompt_ui_components::grouped::GroupedRow;
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::El;
use systemprompt_ui_sections::settings::{
    PushPermission, SettingsIntent, SettingsSection, SettingsState, ThemeChoice, UpdateState,
};

use super::Send;
use super::parts::{Group, glyph};
use super::words::PageWords;
use crate::settings::nav;

const GROUPS: [&[SettingsSection]; 3] = [
    &[
        SettingsSection::Models,
        SettingsSection::Agents,
        SettingsSection::Servers,
        SettingsSection::Permissions,
    ],
    &[
        SettingsSection::Appearance,
        SettingsSection::Notifications,
        SettingsSection::Shortcuts,
    ],
    &[SettingsSection::Updates, SettingsSection::About],
];

pub(super) const fn scheme(choice: ThemeChoice) -> PageWords {
    match choice {
        ThemeChoice::System => PageWords::System,
        ThemeChoice::Light => PageWords::Light,
        ThemeChoice::Dark => PageWords::Dark,
    }
}

fn push(state: &SettingsState) -> Option<PageWords> {
    let push = state.push.ready()?;
    Some(match push.permission {
        PushPermission::Granted if push.on => PageWords::On,
        PushPermission::Denied => PageWords::NotAllowed,
        PushPermission::Granted | PushPermission::NotAsked | PushPermission::Unknown => {
            PageWords::Off
        },
    })
}

// Why: the value a page holds now, shown at the trailing edge of its row,
// so the list answers the common question without a push.
#[must_use]
pub fn summary(state: &SettingsState, section: SettingsSection) -> Option<String> {
    let l = state.locale;
    let word = |w: PageWords| w.text(l).to_owned();
    match section {
        SettingsSection::Account => state.account.ready().map(|a| a.instance.clone()),
        SettingsSection::Models => {
            let models = state.models.ready()?;
            let at = models.default.as_ref()?;
            models
                .rows
                .iter()
                .find(|m| m.id == *at)
                .map(|m| m.name.clone())
        },
        SettingsSection::Agents => {
            let agents = state.agents.ready()?;
            let at = agents.default.as_ref()?;
            agents
                .rows
                .iter()
                .find(|a| a.id == *at)
                .map(|a| a.name.clone())
        },
        SettingsSection::Servers => state.servers.ready().map(|rows| rows.len().to_string()),
        SettingsSection::Permissions => state.policy.ready().map(|p| p.by.clone()),
        SettingsSection::Appearance => state.look.ready().map(|look| word(scheme(look.scheme))),
        SettingsSection::Notifications => push(state).map(word),
        SettingsSection::Updates => state.update.ready().map(|u| match u.state {
            UpdateState::Unknown | UpdateState::Current => u.version.clone(),
            UpdateState::Available => word(PageWords::UpdateAvailable),
            UpdateState::Required { .. } => word(PageWords::UpdateRequired),
        }),
        SettingsSection::About => state.about.ready().map(|a| a.version.clone()),
        SettingsSection::Shortcuts => None,
    }
}

fn open<S: 'static>(send: Send<S>, section: SettingsSection) -> impl Fn(&mut S) + 'static {
    move |st: &mut S| send(st, SettingsIntent::Open(section))
}

fn page_row<S: 'static>(
    t: &Tokens,
    state: &SettingsState,
    section: SettingsSection,
    send: Send<S>,
) -> El {
    let mut row = GroupedRow::new(
        format!("section-{}", section.id()),
        section.title_in(state.locale),
    )
    .leading(glyph(t, nav::glyph(section), t.phone.text_secondary))
    .chevron()
    .on_press(open(send, section));
    if let Some(value) = summary(state, section) {
        row = row.meta(value);
    }
    row.build(t).role("link")
}

fn who<S: 'static>(t: &Tokens, state: &SettingsState, send: Send<S>) -> El {
    let l = state.locale;
    let account = state.account.ready();
    let name = account
        .and_then(|a| a.user.clone())
        .unwrap_or_else(|| PageWords::SignedIn.text(l).to_owned());
    let mut row = GroupedRow::new("section-account", name.clone())
        .leading(Avatar::new(name.clone(), name).build(t))
        .label(SettingsSection::Account.title_in(l))
        .chevron()
        .on_press(open(send, SettingsSection::Account));
    if let Some(account) = account {
        row = row.subtitle(account.instance.clone());
    }
    Group::new("account", vec![row.build(t).role("link")]).draw(t)
}

pub(super) fn groups<S: 'static>(t: &Tokens, state: &SettingsState, send: Send<S>) -> Vec<El> {
    let offered = state.sections();
    let mut out = vec![who(t, state, send)];
    for (i, group) in GROUPS.iter().enumerate() {
        let rows: Vec<El> = group
            .iter()
            .filter(|section| offered.contains(section))
            .map(|section| page_row(t, state, *section, send))
            .collect();
        if !rows.is_empty() {
            let key = format!("pages-{i}");
            out.push(Group::new(&key, rows).leading(t.icons.md).draw(t));
        }
    }
    out
}
