// Settings in each of its four languages: the page's title, the Appearance
// page's language row listing every language by its own name with the
// current one chosen, and a pick handing the chosen language to the host.

use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::theme::rune::motion_gate::Run;
use systemprompt_ui_views::components::theme::rune::{Cx, El};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::settings::{
    SettingsExtras, SettingsHost, SettingsIntent, SettingsModel, SettingsOffers, SettingsSection,
    settings_with,
};

use crate::settings_host::{self, SettingsApp};
use crate::views_support::{BRAND, REGULAR, find, read, run};

struct Spoken {
    app: SettingsApp,
    locale: Locale,
}

fn view(s: &Spoken, _: &mut Cx<Spoken>) -> El {
    let a = &s.app;
    let model = SettingsModel {
        offers: SettingsOffers {
            sections: &a.sections,
            brand: a.offer_brand,
        },
        section: a.section,
        load: a.load.clone(),
        account: &a.account,
        models: &a.models,
        default_model: a.default_model.clone(),
        rules: &a.rules,
        catalog: &a.catalog,
        draft: &a.draft,
        theme: a.theme,
        brand: a.brand,
        about: &a.about,
        search: &a.search,
        saves: &a.saves,
        reduced_motion: true,
    };
    let host = SettingsHost {
        send: |s: &mut Spoken, intent| settings_host::apply(&mut s.app, intent),
        governance: |_, _| {},
        permission: |s| &mut s.app.draft.permission,
        pattern: |s| &mut s.app.draft.pattern,
        search: |s| &mut s.app.search,
    };
    let extras = SettingsExtras {
        locale: s.locale,
        ..SettingsExtras::default()
    };
    settings_with(a.tokens(), &model, a.size, host, &extras)
}

const SAID: [(Locale, &str, &str); 4] = [
    (Locale::En, "Settings", "App language"),
    (Locale::Es, "Ajustes", "Idioma de la aplicación"),
    (Locale::Fr, "Réglages", "Langue de l'application"),
    (Locale::Nl, "Instellingen", "Taal van de app"),
];

#[test]
fn every_language_names_the_page_and_lists_the_languages_by_their_own_names() {
    for (locale, title, row) in SAID {
        let mut app = SettingsApp::new(BRAND, false, SizeClass::Regular);
        app.section = Some(SettingsSection::Appearance);
        let mut rt = run(Spoken { app, locale }, view, REGULAR, false);
        assert_eq!(
            find(&rt, "settings-title").label.as_deref(),
            Some(title),
            "{locale:?}"
        );
        assert_eq!(
            find(&rt, "language").label.as_deref(),
            Some(row),
            "{locale:?}"
        );
        for (i, each) in Locale::ALL.iter().enumerate() {
            let option = find(&rt, &format!("language-{i}"));
            assert_eq!(option.label.as_deref(), Some(each.endonym()), "{locale:?}");
        }
        Run::tap(&mut rt, "language-3");
        rt.frame(0.0);
        let sent = read(&mut rt, |s| s.app.intents.last().cloned());
        assert_eq!(
            sent,
            Some(SettingsIntent::SetLocale(Locale::Nl)),
            "{locale:?}"
        );
    }
}
