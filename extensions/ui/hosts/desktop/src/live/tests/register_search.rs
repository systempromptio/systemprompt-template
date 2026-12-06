//! The window's search finds the accounts page: the palette ranks the
//! Settings page that holds the account and the instance for a word of its
//! title in each language, lists it for a signed-in person only, and a choice
//! opens that page.

use systemprompt_device::view::AccountStatus;
use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::palette::rank;
use systemprompt_ui_views::frame::FrameOffers;
use systemprompt_ui_views::settings::SettingsSection;

use super::super::{LiveApp, palette};
use super::{account, app, signed_in};

const ACCOUNT_PAGE: &str = "Settings:account";

fn hits(app: &LiveApp, query: &str) -> Vec<String> {
    let entries = palette::entries(app, FrameOffers::ALL, &app.destinations());
    rank(&entries, query)
        .into_iter()
        .filter_map(|hit| entries.get(hit.index).map(|entry| entry.id.clone()))
        .collect()
}

fn first_word(locale: Locale) -> String {
    SettingsSection::Account
        .title_in(locale)
        .split_whitespace()
        .next()
        .unwrap_or_default()
        .to_lowercase()
}

#[test]
fn a_word_of_the_accounts_page_title_finds_it_in_each_language() {
    for locale in Locale::ALL {
        let mut app = signed_in();
        app.locale = locale;
        let query = first_word(locale);
        assert!(!query.is_empty(), "{locale:?}");
        assert!(
            hits(&app, &query).iter().any(|id| id == ACCOUNT_PAGE),
            "{query:?} does not find the accounts page in {locale:?}"
        );
    }
}

#[test]
fn the_word_instance_finds_the_accounts_page_where_the_instance_is_managed() {
    let app = signed_in();
    assert!(hits(&app, "instance").iter().any(|id| id == ACCOUNT_PAGE));
}

#[test]
fn a_search_that_names_no_page_finds_none() {
    let app = signed_in();
    assert_eq!(hits(&app, "zzzz no such page"), Vec::<String>::new());
}

#[test]
fn the_accounts_page_is_listed_for_a_signed_in_person_and_a_choice_opens_it() {
    let mut app = signed_in();
    assert!(hits(&app, "account").iter().any(|id| id == ACCOUNT_PAGE));
    palette::run(&mut app, ACCOUNT_PAGE);
    assert!(app.settings_open());
    assert_eq!(app.settings.section, Some(SettingsSection::Account));
}

#[test]
fn a_person_who_is_signed_out_is_not_offered_the_page() {
    let app = app(account(AccountStatus::SignedOut));
    assert!(app.needs_sign_in());
    assert!(!hits(&app, "account").iter().any(|id| id == ACCOUNT_PAGE));
}
