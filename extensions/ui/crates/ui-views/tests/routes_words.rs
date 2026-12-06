// Every route the window opens by name has its label in every language: the
// destinations (sidebar rows, chords and palette entries), the frame's own
// commands, the palette's groups and each Settings page's title. A label is
// never empty and never left in English unless it is the product's own name
// for the page (Drive and Brain read the same in each language).
use std::collections::BTreeSet;

use systemprompt_ui_views::components::glyphs as kit_glyphs;
use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::frame::{
    Destination, FrameOffers, destination_entries_in, destination_keys, frame_commands,
    palette_entries_in,
};
use systemprompt_ui_views::settings::SettingsSection;

// Why: the destinations whose name is the product's own and so reads the
// same in a language, or is that language's own word already.
const SAME_AS_ENGLISH: [(&str, Locale); 6] = [
    ("drive", Locale::Es),
    ("drive", Locale::Fr),
    ("drive", Locale::Nl),
    ("brain", Locale::Es),
    ("brain", Locale::Fr),
    ("brain", Locale::Nl),
];
const ALSO_SAME_IN_DUTCH: [&str; 2] = ["notifications", "governance"];
const GO_TO: [(Locale, &str); 4] = [
    (Locale::En, "Go to"),
    (Locale::Es, "Ir a"),
    (Locale::Fr, "Aller à"),
    (Locale::Nl, "Ga naar"),
];

fn may_match_english(id: &str, locale: Locale) -> bool {
    SAME_AS_ENGLISH.contains(&(id, locale))
        || (locale == Locale::Nl && ALSO_SAME_IN_DUTCH.contains(&id))
}

#[test]
fn every_destination_has_its_label_in_every_language() {
    assert!(destination_keys().len() >= 5);
    for key in destination_keys() {
        for locale in Locale::ALL {
            let said = key.label_in(locale);
            assert!(!said.trim().is_empty(), "{} in {locale:?}", key.id);
            assert!(!said.contains("{{"), "{} in {locale:?}: {said}", key.id);
        }
        assert_eq!(key.label_in(Locale::En), key.label, "{}", key.id);
    }
}

#[test]
fn a_destination_label_is_translated_unless_it_is_the_products_own_name() {
    for key in destination_keys() {
        for locale in [Locale::Es, Locale::Fr, Locale::Nl] {
            let same = key.label_in(locale) == key.label_in(Locale::En);
            assert!(
                !same || may_match_english(key.id, locale),
                "{} is left in English in {locale:?}",
                key.id
            );
        }
    }
}

#[test]
fn a_destination_is_listed_in_the_palette_under_its_group_in_each_language() {
    let listed: Vec<Destination> = destination_keys()
        .iter()
        .map(|key| Destination {
            id: key.id.to_owned(),
            label: key.label.to_owned(),
            icon: &kit_glyphs::INBOX,
            count: None,
            selected: false,
            unavailable: None,
        })
        .collect();
    for (locale, group) in GO_TO {
        let entries = destination_entries_in(&listed, locale);
        assert_eq!(entries.len(), listed.len(), "{locale:?}");
        for entry in &entries {
            assert_eq!(entry.group, group, "{} in {locale:?}", entry.id);
        }
    }
}

#[test]
fn every_frame_command_has_its_label_and_group_in_every_language() {
    let mut ids = BTreeSet::new();
    for command in frame_commands() {
        assert!(ids.insert(command.id), "{} is listed twice", command.id);
        for locale in Locale::ALL {
            assert!(
                !command.label_in(locale).trim().is_empty(),
                "{} in {locale:?}",
                command.id
            );
            assert!(
                !command.group_in(locale).trim().is_empty(),
                "{} group in {locale:?}",
                command.id
            );
        }
        assert_eq!(
            command.label_in(Locale::En),
            command.label,
            "{}",
            command.id
        );
        assert_eq!(
            command.group_in(Locale::En),
            command.group,
            "{}",
            command.id
        );
    }
}

#[test]
fn the_palette_lists_the_same_entries_in_every_language() {
    let ids = |locale| -> Vec<String> {
        palette_entries_in(FrameOffers::ALL, locale)
            .into_iter()
            .map(|entry| entry.id)
            .collect()
    };
    let english = ids(Locale::En);
    assert!(!english.is_empty());
    for locale in Locale::ALL {
        assert_eq!(ids(locale), english, "{locale:?}");
        for entry in palette_entries_in(FrameOffers::ALL, locale) {
            assert!(!entry.label.trim().is_empty(), "{} in {locale:?}", entry.id);
            assert!(!entry.group.trim().is_empty(), "{} in {locale:?}", entry.id);
        }
    }
}

#[test]
fn every_settings_page_has_a_title_in_every_language_and_no_two_share_one() {
    for locale in Locale::ALL {
        let titles: BTreeSet<&str> = SettingsSection::ALL
            .iter()
            .map(|section| section.title_in(locale))
            .collect();
        assert_eq!(titles.len(), SettingsSection::ALL.len(), "{locale:?}");
        assert!(titles.iter().all(|t| !t.trim().is_empty()), "{locale:?}");
    }
}
