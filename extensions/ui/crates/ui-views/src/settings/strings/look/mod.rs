//! The settings sections' names and the appearance page's words, one table
//! per language.

use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::super::prefs::{FollowUp, MotionPref};
use super::super::{SettingsSection, ThemeChoice};
use crate::frame::TimelineWidth;

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    /// The words of the sections' names and the appearance page.
    pub(crate) enum LookWords {
        SecAccount,
        SecModels,
        SecAgents,
        SecServers,
        SecPermissions,
        SecAppearance,
        SecNotifications,
        SecShortcuts,
        SecUpdates,
        SecAbout,
        TabAccount,
        TabModels,
        TabAgents,
        TabServers,
        TabPermissions,
        TabShortcuts,
        AboutAccount,
        AboutModels,
        AboutAgents,
        AboutServers,
        AboutPermissions,
        AboutAppearance,
        AboutNotifications,
        AboutShortcuts,
        AboutUpdates,
        AboutAbout,
        Scheme,
        Brand,
        ColourTheme,
        GroupTheme,
        GroupLayout,
        GroupConversation,
        GroupText,
        GroupMotion,
        GroupLanguage,
        AppLanguage,
        Timeline,
        FollowUp,
        CollapseLong,
        CollapseLongAbout,
        WrapCode,
        WrapCodeAbout,
        ShowAgent,
        ShowAgentAbout,
        UiFont,
        UiFontHint,
        CodeFont,
        CodeFontHint,
        ThemeFont,
        FontSize,
        Zoom,
        ReduceMotion,
        Focused,
        FocusedAbout,
        Comfortable,
        ComfortableAbout,
        Wide,
        WideAbout,
        Queue,
        QueueAbout,
        Steer,
        SteerAbout,
        System,
        SystemAbout,
        MotionOn,
        MotionOnAbout,
        MotionOff,
        MotionOffAbout,
        SizeSmall,
        SizeDefault,
        SizeLarge,
        SizeLarger,
        SizeLargest,
        ZoomPercent,
        Light,
        Dark,
    }
}

impl Catalogue for LookWords {
    fn text(self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => en::text(self),
            Locale::Es => es::text(self),
            Locale::Fr => fr::text(self),
            Locale::Nl => nl::text(self),
        }
    }
}

#[must_use]
pub(crate) fn section(l: Locale, section: SettingsSection) -> &'static str {
    match section {
        SettingsSection::Account => LookWords::SecAccount,
        SettingsSection::Models => LookWords::SecModels,
        SettingsSection::Agents => LookWords::SecAgents,
        SettingsSection::Servers => LookWords::SecServers,
        SettingsSection::Permissions => LookWords::SecPermissions,
        SettingsSection::Appearance => LookWords::SecAppearance,
        SettingsSection::Notifications => LookWords::SecNotifications,
        SettingsSection::Shortcuts => LookWords::SecShortcuts,
        SettingsSection::Updates => LookWords::SecUpdates,
        SettingsSection::About => LookWords::SecAbout,
    }
    .text(l)
}

// Why: the one line under a page's title saying what the page holds.
#[must_use]
pub(crate) fn about_section(l: Locale, section: SettingsSection) -> &'static str {
    match section {
        SettingsSection::Account => LookWords::AboutAccount,
        SettingsSection::Models => LookWords::AboutModels,
        SettingsSection::Agents => LookWords::AboutAgents,
        SettingsSection::Servers => LookWords::AboutServers,
        SettingsSection::Permissions => LookWords::AboutPermissions,
        SettingsSection::Appearance => LookWords::AboutAppearance,
        SettingsSection::Notifications => LookWords::AboutNotifications,
        SettingsSection::Shortcuts => LookWords::AboutShortcuts,
        SettingsSection::Updates => LookWords::AboutUpdates,
        SettingsSection::About => LookWords::AboutAbout,
    }
    .text(l)
}

// Why: a page's short name in the settings sidebar; its heading says it in
// full.
#[must_use]
pub(crate) fn tab(l: Locale, section: SettingsSection) -> &'static str {
    match section {
        SettingsSection::Account => LookWords::TabAccount,
        SettingsSection::Models => LookWords::TabModels,
        SettingsSection::Agents => LookWords::TabAgents,
        SettingsSection::Servers => LookWords::TabServers,
        SettingsSection::Permissions => LookWords::TabPermissions,
        SettingsSection::Shortcuts => LookWords::TabShortcuts,
        SettingsSection::Appearance
        | SettingsSection::Notifications
        | SettingsSection::Updates
        | SettingsSection::About => return self::section(l, section),
    }
    .text(l)
}

#[must_use]
pub(crate) fn theme(l: Locale, choice: ThemeChoice) -> &'static str {
    match choice {
        ThemeChoice::System => LookWords::System,
        ThemeChoice::Light => LookWords::Light,
        ThemeChoice::Dark => LookWords::Dark,
    }
    .text(l)
}

// Why: a choice's words and the one line under them, in `l`.
fn pair(l: Locale, (words, about): (LookWords, Option<LookWords>)) -> (String, &'static str) {
    (words.text(l).to_owned(), about.map_or("", |a| a.text(l)))
}

#[must_use]
pub(crate) fn timeline(l: Locale, width: TimelineWidth) -> (String, &'static str) {
    let keys = match width {
        TimelineWidth::Focused => (LookWords::Focused, LookWords::FocusedAbout),
        TimelineWidth::Comfortable => (LookWords::Comfortable, LookWords::ComfortableAbout),
        TimelineWidth::Wide => (LookWords::Wide, LookWords::WideAbout),
    };
    pair(l, (keys.0, Some(keys.1)))
}

#[must_use]
pub(crate) fn follow_up(l: Locale, follow: FollowUp) -> (String, &'static str) {
    let keys = match follow {
        FollowUp::Queue => (LookWords::Queue, LookWords::QueueAbout),
        FollowUp::Steer => (LookWords::Steer, LookWords::SteerAbout),
    };
    pair(l, (keys.0, Some(keys.1)))
}

#[must_use]
pub(crate) fn motion(l: Locale, pref: MotionPref) -> (String, &'static str) {
    let keys = match pref {
        MotionPref::System => (LookWords::System, LookWords::SystemAbout),
        MotionPref::On => (LookWords::MotionOn, LookWords::MotionOnAbout),
        MotionPref::Off => (LookWords::MotionOff, LookWords::MotionOffAbout),
    };
    pair(l, (keys.0, Some(keys.1)))
}

#[must_use]
pub(crate) fn font_size(l: Locale, step: i8) -> (String, &'static str) {
    let words = match step {
        ..=-1 => LookWords::SizeSmall,
        0 => LookWords::SizeDefault,
        1 => LookWords::SizeLarge,
        2 => LookWords::SizeLarger,
        _ => LookWords::SizeLargest,
    };
    pair(l, (words, None))
}

// Why: a zoom level as the steps name it, the percentage in the language's
// own spacing.
#[must_use]
pub(crate) fn zoom(l: Locale, percent: u16) -> (String, &'static str) {
    let step = super::super::ZOOM_STEPS
        .into_iter()
        .find(|s| percent <= *s)
        .unwrap_or(percent);
    let number = step.to_string();
    (LookWords::ZoomPercent.say(l, &[("percent", &number)]), "")
}
