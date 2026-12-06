//! The Settings page as the live window draws it: the account, the models,
//! the rules, the catalog and Appearance with the layout and the look,
//! each read from the live state.

use systemprompt_ui_views::components::theme::Tokens;
use systemprompt_ui_views::components::theme::rune::El;
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::governance::PageLoad;
use systemprompt_ui_views::settings::{
    Prefs as ViewPrefs, PrefsAccess, SettingsExtras, SettingsModel, SettingsSection, settings_with,
};
use systemprompt_ui_views::transcript::RowRef;

use super::LiveApp;
use super::look::WITHHELD;
use super::settings::{OFFERS, S_HOST, about_facts, installed_brand};

pub fn page(app: &LiveApp, t: &'static Tokens, size: SizeClass, reduced_motion: bool) -> El {
    let account = app.account_facts();
    let models = app.model_choices();
    let about = about_facts();
    let rules_failed = app
        .settings
        .rules
        .failed
        .as_ref()
        .filter(|_| app.settings.section == Some(SettingsSection::Permissions))
        .map(ToString::to_string);
    let load = app
        .settings
        .failure
        .clone()
        .or(rules_failed)
        .map(|cause| PageLoad::Failed { cause })
        .or_else(|| app.section_load())
        .unwrap_or(PageLoad::Ready);
    let rules = app.settings.rules.rows();
    let catalog = app.settings_catalog();
    let model = SettingsModel {
        offers: OFFERS,
        section: app.settings.section,
        load,
        account: &account,
        models: &models,
        default_model: app.model.clone().map(RowRef),
        rules: &rules,
        catalog: &catalog,
        draft: &app.settings.draft,
        theme: app.settings.theme,
        brand: installed_brand(),
        about: &about,
        search: &app.settings.search,
        saves: &app.settings.saves,
        reduced_motion,
    };
    // Why: Appearance draws the layout and the look as the window holds
    // them and hands each change to the same method the palette uses; a
    // choice the window cannot apply is withheld, so not drawn.
    let look = app.settings.look;
    let update = app.update_view();
    let extras = SettingsExtras {
        prefs: Some(PrefsAccess {
            prefs: ViewPrefs {
                layout: app.settings.layout,
                chat_size: app.settings.chat_size,
                follow_up: look.follow_up,
                zoom: look.zoom,
                reduce_motion: look.reduce_motion,
                sidebar: app.sidebar_pin_rows(),
                ..ViewPrefs::default()
            },
            themes: Vec::new(),
            brands_switchable: false,
            fonts: None,
            set: super::layout::set_pref,
            withheld: &WITHHELD,
        }),
        updates: Some(super::update::view::settings_access(app, &update, t)),
        acting: super::accounts::acting(app),
        locale: app.locale,
        ..SettingsExtras::default()
    };
    settings_with(t, &model, size, S_HOST, &extras)
}
