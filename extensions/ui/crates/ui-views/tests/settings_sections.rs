// Settings' sections at every size class, brand and scheme: the two panes
// at Regular and Wide and the list at Compact, the rule list and its
// editor's validation, the shortcut sheet and its search, and each
// control's save in flight and its rollback.

use systemprompt_screens::config::Action;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::settings::{
    RuleDraft, SECTION_HEADING, SaveState, SettingsOffers, SettingsSection, layer_tabs,
    shortcut_groups, validate,
};

use crate::settings_host::{SettingsApp, view};
use crate::views_support::{
    BRAND, COMPACT, REGULAR, assert_state, assert_still, find, has, keys_with, matrix, run, sizes,
};

#[test]
fn every_section_draws_at_every_size_brand_and_scheme() {
    for (brand, dark) in matrix() {
        for (size, window) in sizes() {
            for section in SettingsSection::ALL {
                let mut app = SettingsApp::new(brand, dark, size);
                app.section = Some(section);
                let rt = run(app, view, window, dark);
                assert_still(&rt);
                assert_state(&rt, size);
                if size.is_compact() && section == SettingsSection::Shortcuts {
                    assert!(
                        !has(&rt, "settings-page-header") && !has(&rt, "section-shortcuts"),
                        "a phone is not offered keyboard shortcuts"
                    );
                    continue;
                }
                let heading = find(&rt, SECTION_HEADING);
                assert_eq!(heading.role, "heading");
                assert!(heading.label.is_some(), "{section:?}");
                if size.is_compact() {
                    assert!(
                        has(&rt, "settings-page-header"),
                        "{section:?} is a pushed page"
                    );
                } else {
                    assert!(
                        !has(&rt, "settings-nav"),
                        "no second navigation column beside the sidebar"
                    );
                    assert!(
                        !has(&rt, "settings-sections"),
                        "the sections are the header's layer, not the page's"
                    );
                    assert_eq!(find(&rt, "settings-section").role, "tabpanel");
                }
            }
        }
    }
}

#[test]
fn only_the_sections_and_controls_the_host_offers_are_drawn() {
    for (size, window) in sizes() {
        let mut app = SettingsApp::new(BRAND, false, size);
        app.sections = vec![SettingsSection::Account, SettingsSection::Appearance];
        app.offer_brand = false;
        app.section = Some(SettingsSection::Appearance);
        let rt = run(app, view, window, false);
        assert_still(&rt);
        assert!(has(&rt, "scheme-control"), "the scheme is always offered");
        assert!(!has(&rt, "brand-control"), "a fixed brand has no chooser");
        let mut app = SettingsApp::new(BRAND, false, size);
        app.sections = vec![SettingsSection::Account, SettingsSection::Appearance];
        app.section = None;
        let offers = SettingsOffers {
            sections: &app.sections,
            brand: false,
        };
        let keys: Vec<String> = layer_tabs(None, &offers, size)
            .into_iter()
            .map(|tab| tab.key)
            .collect();
        assert_eq!(keys, ["settings.account", "settings.appearance"]);
        let rt = run(app, view, window, false);
        if size.is_compact() {
            assert!(!has(&rt, "section-models") && !has(&rt, "section-about"));
            assert!(has(&rt, "section-account") && has(&rt, "section-appearance"));
        }
    }
}

#[test]
fn the_sections_are_the_header_layer_at_regular_and_in_the_page_at_compact() {
    for (size, window) in sizes() {
        let mut app = SettingsApp::new(BRAND, false, size);
        app.section = None;
        let rt = run(app, view, window, false);
        if size.is_compact() {
            assert_eq!(find(&rt, "settings-sections").role, "list");
            assert!(has(&rt, "section-account"));
        } else {
            assert!(!has(&rt, "settings-sections"), "{size:?}");
            assert!(keys_with(&rt, "section-").is_empty(), "{size:?}");
            assert!(has(&rt, "settings-section"));
        }
    }
    let offers = SettingsOffers {
        sections: &SettingsSection::ALL,
        brand: true,
    };
    let tabs = layer_tabs(
        Some(SettingsSection::Appearance),
        &offers,
        SizeClass::Regular,
    );
    assert_eq!(tabs.len(), SettingsSection::ALL.len());
    assert_eq!(
        tabs.first().map(|tab| tab.key.as_str()),
        Some("settings.account")
    );
    let selected: Vec<&str> = tabs
        .iter()
        .filter(|tab| tab.selected)
        .map(|tab| tab.key.as_str())
        .collect();
    assert_eq!(selected, ["settings.appearance"]);
    let compact = layer_tabs(None, &offers, SizeClass::Compact);
    assert!(compact.iter().all(|tab| tab.key != "settings.shortcuts"));
    assert!(compact.first().is_some_and(|tab| tab.selected));
}

#[test]
fn at_compact_settings_opens_on_its_list() {
    for (brand, dark) in matrix() {
        let rt = run(
            SettingsApp::new(brand, dark, SizeClass::Compact),
            view,
            COMPACT,
            dark,
        );
        assert_state(&rt, SizeClass::Compact);
        let rows = keys_with(&rt, "section-");
        assert_eq!(
            rows.iter().filter(|k| !k.ends_with("-title")).count(),
            SettingsSection::ALL.len() - 1,
            "every section but the keyboard shortcuts"
        );
        assert!(!has(&rt, "section-shortcuts"));
        assert_eq!(find(&rt, "section-account").role, "link");
        assert!(!has(&rt, "settings-page-header"));
    }
}

#[test]
fn rules_read_as_chips_with_scope_and_source() {
    let mut app = SettingsApp::new(BRAND, false, SizeClass::Regular);
    app.section = Some(SettingsSection::Permissions);
    let rt = run(app, view, REGULAR, false);
    let deny = find(&rt, "rule-r2");
    assert_eq!(deny.role, "listitem");
    assert_eq!(
        deny.label.as_deref(),
        Some("Deny: bash rm -rf *, Organisation policy")
    );
    assert!(
        has(&rt, "rule-r1-remove"),
        "a rule in your settings can be removed"
    );
    assert!(
        !has(&rt, "rule-r2-remove") && has(&rt, "rule-r2-managed"),
        "a policy rule cannot"
    );
    assert_eq!(find(&rt, "rule-editor").role, "form");
}

fn draft(permission: &str, pattern: &str) -> RuleDraft {
    RuleDraft {
        permission: TextEdit::new(permission),
        pattern: TextEdit::new(pattern),
        action: Action::Deny,
        tried: true,
    }
}

#[test]
fn the_editor_says_what_is_wrong_and_how_to_fix_it_on_the_field() {
    let rules = SettingsApp::new(BRAND, false, SizeClass::Regular).rules;
    let empty = validate(&draft("", ""), &rules);
    assert!(
        empty
            .permission
            .as_deref()
            .is_some_and(|e| e.contains("such as bash"))
    );
    assert!(empty.pattern.as_deref().is_some_and(|e| e.contains("*")));
    let spaced = validate(&draft("web fetch", "*"), &rules);
    assert!(
        spaced
            .permission
            .as_deref()
            .is_some_and(|e| e.contains("remove the spaces"))
    );
    let twice = validate(&draft("bash", "git *"), &rules);
    assert!(
        twice
            .pattern
            .as_deref()
            .is_some_and(|e| e.contains("exists already"))
    );
    assert!(validate(&draft("edit", "src/*"), &rules).is_empty());

    let mut app = SettingsApp::new(BRAND, false, SizeClass::Regular);
    app.section = Some(SettingsSection::Permissions);
    app.draft = draft("", "");
    let rt = run(app, view, REGULAR, false);
    let field = find(&rt, "rule-permission");
    assert!(
        field
            .description
            .as_deref()
            .is_some_and(|d| d.contains("such as bash")),
        "{:?}",
        field.description
    );
}

#[test]
fn the_shortcut_sheet_lists_every_group_and_filters() {
    let groups = shortcut_groups();
    for title in [
        "Window",
        "Conversation",
        "Composer",
        "Governance",
        "Inbox",
        "Settings",
        "Sign in",
    ] {
        assert!(
            groups
                .iter()
                .any(|g| g.title == title && !g.rows.is_empty()),
            "{title}"
        );
    }
    let mut app = SettingsApp::new(BRAND, false, SizeClass::Regular);
    app.section = Some(SettingsSection::Shortcuts);
    let all = run(app, view, REGULAR, false);
    let every = keys_with(&all, "shortcut-group-").len();
    let mut app = SettingsApp::new(BRAND, false, SizeClass::Regular);
    app.section = Some(SettingsSection::Shortcuts);
    app.search = TextEdit::new("sidebar");
    let some = run(app, view, REGULAR, false);
    assert!(keys_with(&some, "shortcut-group-").len() < every);
    let mut app = SettingsApp::new(BRAND, false, SizeClass::Regular);
    app.section = Some(SettingsSection::Shortcuts);
    app.search = TextEdit::new("zzzz no such thing");
    assert!(has(&run(app, view, REGULAR, false), "shortcuts-empty"));
}

#[test]
fn every_listed_shortcut_has_a_key_in_the_neutral_notation() {
    let mut app = SettingsApp::new(BRAND, false, SizeClass::Regular);
    app.section = Some(SettingsSection::Shortcuts);
    let rt = run(app, view, REGULAR, false);
    for e in rt.elements() {
        let label = e.label.unwrap_or_default();
        assert!(!label.ends_with(": Command palette"), "{label}");
        assert!(!label.contains("Cmd"), "{label}");
    }
    for group in shortcut_groups() {
        for row in group.rows {
            if let Some(keys) = row.keys {
                assert!(!keys.contains("Cmd"), "{}: {keys}", row.action);
            }
        }
    }
}

#[test]
fn a_save_shows_in_flight_and_a_refusal_says_why_the_value_went_back() {
    for (key, section) in [
        ("scheme", SettingsSection::Appearance),
        ("default-model", SettingsSection::Models),
        ("rule-r1", SettingsSection::Permissions),
    ] {
        let mut app = SettingsApp::new(BRAND, false, SizeClass::Regular);
        app.section = Some(section);
        app.saves.set(key, SaveState::Saving);
        let rt = run(app, view, REGULAR, false);
        let saving = find(&rt, &format!("{key}-saving"));
        assert_eq!(saving.role, "status", "{key}");

        let mut app = SettingsApp::new(BRAND, false, SizeClass::Regular);
        app.section = Some(section);
        app.saves.set(
            key,
            SaveState::Refused {
                cause: "The instance policy fixes this setting".to_owned(),
            },
        );
        let rt = run(app, view, REGULAR, false);
        let banner = find(&rt, &format!("{key}-refused"));
        assert_eq!(banner.role, "alert", "a rollback is a callout: {key}");
        let words = format!("{:?} {:?}", banner.label, banner.description);
        assert!(
            words.contains("fixes this setting") && words.contains("previous value is back"),
            "{key}: {words}"
        );
    }
}
