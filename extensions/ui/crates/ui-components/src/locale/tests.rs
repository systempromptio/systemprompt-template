//! Tests for the locale layer: choosing the language, filling placeholders,
//! plural forms, relative times and dates in each language, and the parity
//! checks `DynWork`'s i18n, languages, strings and Drive strings tests pin.

use super::parity::{Finding, assert_parity, findings};
use super::strings::LocaleWords;
use super::{
    Catalogue, Elapsed, Form, Locale, Month, Plural, ago, date, fill, placeholders, single_brace,
};
use systemprompt_models::session::time::Ago;

#[test]
fn a_tag_is_read_from_its_primary_subtag() {
    assert_eq!(Locale::parse("es"), Some(Locale::Es));
    assert_eq!(Locale::parse("es-ES"), Some(Locale::Es));
    assert_eq!(Locale::parse("fr_FR.UTF-8"), Some(Locale::Fr));
    assert_eq!(Locale::parse(" NL "), Some(Locale::Nl));
    assert_eq!(Locale::parse("en@euro"), Some(Locale::En));
    assert_eq!(Locale::parse("de-DE"), None);
    assert_eq!(Locale::parse(""), None);
}

#[test]
fn the_preference_wins_then_the_system_then_english() {
    assert_eq!(Locale::choose(Some("nl"), Some("fr-FR")), Locale::Nl);
    assert_eq!(Locale::choose(Some("de"), Some("fr-FR")), Locale::Fr);
    assert_eq!(Locale::choose(None, Some("es_ES")), Locale::Es);
    assert_eq!(Locale::choose(None, Some("ja-JP")), Locale::En);
    assert_eq!(Locale::choose(None, None), Locale::En);
}

#[test]
fn every_language_has_its_own_tag_and_name() {
    let tags: Vec<_> = Locale::ALL.into_iter().map(Locale::tag).collect();
    assert_eq!(tags, ["en", "es", "fr", "nl"]);
    assert!(
        Locale::ALL
            .iter()
            .all(|l| Locale::parse(l.tag()) == Some(*l))
    );
    assert_eq!(Locale::Fr.endonym(), "Français");
}

#[test]
fn placeholders_are_filled_by_name_and_unknown_ones_stay() {
    let args = [("name", "plan.docx"), ("count", "3")];
    assert_eq!(fill("«{{name}}» subido", &args), "«plan.docx» subido");
    assert_eq!(fill("{{count}} of {{count}}", &args), "3 of 3");
    assert_eq!(fill("{{who}} left", &args), "{{who}} left");
    assert_eq!(fill("a {{ b }} {{", &args), "a {{ b }} {{");
    assert_eq!(
        placeholders("{{year}} {{day}} {{month}}"),
        ["day", "month", "year"]
    );
}

#[test]
fn a_single_brace_placeholder_is_found() {
    assert!(single_brace("Uploading {name}"));
    assert!(!single_brace("Uploading {{name}}"));
    assert!(!single_brace("a { b } c"));
}

#[test]
fn french_counts_nought_as_one() {
    assert_eq!(Form::of(Locale::Fr, 0), Form::One);
    assert_eq!(Form::of(Locale::Fr, 1), Form::One);
    assert_eq!(Form::of(Locale::Fr, 2), Form::Other);
    for locale in [Locale::En, Locale::Es, Locale::Nl] {
        assert_eq!(Form::of(locale, 0), Form::Other);
        assert_eq!(Form::of(locale, 1), Form::One);
        assert_eq!(Form::of(locale, 2), Form::Other);
    }
}

#[test]
fn a_plural_fills_its_count() {
    let minutes = Plural::new(LocaleWords::MinuteOne, LocaleWords::MinuteOther);
    assert_eq!(minutes.say(Locale::En, 1, &[]), "1 minute ago");
    assert_eq!(minutes.say(Locale::Nl, 5, &[]), "5 minuten geleden");
}

#[test]
fn an_age_is_rounded_down_to_its_largest_unit() {
    assert_eq!(Elapsed::from_seconds(59), Elapsed::Now);
    assert_eq!(Elapsed::from_seconds(60), Elapsed::Minutes(1));
    assert_eq!(Elapsed::from_seconds(3599), Elapsed::Minutes(59));
    assert_eq!(Elapsed::from_seconds(3600), Elapsed::Hours(1));
    assert_eq!(Elapsed::from_seconds(86_400), Elapsed::Days(1));
    assert_eq!(Elapsed::from_seconds(604_800), Elapsed::Weeks(1));
    assert_eq!(Elapsed::from_ago(Ago::Hours(3)), Elapsed::Hours(3));
    assert_eq!(Elapsed::from_ago(Ago::JustNow), Elapsed::Now);
}

#[test]
fn an_age_is_said_in_the_apps_language() {
    let cases = [
        (Elapsed::Now, ["now", "ahora", "maintenant", "nu"]),
        (
            Elapsed::Minutes(2),
            [
                "2 minutes ago",
                "hace 2 minutos",
                "il y a 2 minutes",
                "2 minuten geleden",
            ],
        ),
        (
            Elapsed::Hours(1),
            [
                "1 hour ago",
                "hace 1 hora",
                "il y a 1 heure",
                "1 uur geleden",
            ],
        ),
        (Elapsed::Days(1), ["yesterday", "ayer", "hier", "gisteren"]),
        (
            Elapsed::Days(3),
            [
                "3 days ago",
                "hace 3 días",
                "il y a 3 jours",
                "3 dagen geleden",
            ],
        ),
        (
            Elapsed::Weeks(1),
            [
                "last week",
                "la semana pasada",
                "la semaine dernière",
                "vorige week",
            ],
        ),
        (
            Elapsed::Weeks(4),
            [
                "4 weeks ago",
                "hace 4 semanas",
                "il y a 4 semaines",
                "4 weken geleden",
            ],
        ),
    ];
    for (elapsed, said) in cases {
        for (locale, want) in Locale::ALL.into_iter().zip(said) {
            assert_eq!(ago(locale, elapsed), want, "{elapsed:?} in {locale:?}");
        }
    }
}

#[test]
fn a_date_is_written_in_each_languages_long_form() {
    assert_eq!(
        date(Locale::En, 2026, Month::December, 3),
        "3 December 2026"
    );
    assert_eq!(
        date(Locale::Es, 2026, Month::December, 3),
        "3 de diciembre de 2026"
    );
    assert_eq!(
        date(Locale::Fr, 2027, Month::January, 1),
        "1er janvier 2027"
    );
    assert_eq!(
        date(Locale::Nl, 2026, Month::August, 14),
        "14 augustus 2026"
    );
    assert_eq!(Month::from_number(12), Some(Month::December));
    assert_eq!(Month::from_number(0), None);
    assert_eq!(Month::from_number(13), None);
}

#[test]
fn the_locale_words_agree_in_every_language() {
    assert_parity::<LocaleWords>();
}

crate::catalogue_keys! {
    enum Broken {
        Drifted,
        Copied,
        Blank,
        Braced,
        Name,
    }
}

impl Catalogue for Broken {
    fn text(self, locale: Locale) -> &'static str {
        match (self, locale) {
            (Self::Drifted, Locale::Es) => "Subiendo {{file}}",
            (Self::Drifted, _) => "Uploading {{name}}",
            (Self::Copied, Locale::Fr) => "Share this document with your team",
            (Self::Copied, _) => "Partager",
            (Self::Blank, Locale::Nl) => " ",
            (Self::Blank, _) => "Vide",
            (Self::Braced, Locale::En) => "Open {name}",
            (Self::Braced, _) => "Abrir {{name}}",
            (Self::Name, _) => "Drive PDF",
        }
    }
}

#[test]
fn parity_names_every_drift_and_lets_names_through() {
    let found = findings::<Broken>();
    let key = |k: &str| k.to_owned();
    assert!(found.contains(&Finding::Placeholders {
        key: key("Drifted"),
        locale: Locale::Es,
        english: vec![key("name")],
        found: vec![key("file")],
    }));
    assert!(!found.contains(&Finding::Untranslated {
        key: key("Copied"),
        locale: Locale::Fr
    }));
    assert!(found.contains(&Finding::Empty {
        key: key("Blank"),
        locale: Locale::Nl
    }));
    assert!(found.contains(&Finding::SingleBrace {
        key: key("Braced"),
        locale: Locale::En
    }));
    assert!(found.contains(&Finding::Placeholders {
        key: key("Braced"),
        locale: Locale::Fr,
        english: vec![],
        found: vec![key("name")],
    }));
    assert!(
        found
            .iter()
            .all(|f| !matches!(f, Finding::Untranslated { key, .. } if key == "Name"))
    );
}

crate::catalogue_keys! {
    enum Lazy {
        Sentence,
    }
}

impl Catalogue for Lazy {
    fn text(self, locale: Locale) -> &'static str {
        match locale {
            Locale::Es => "Comparte este documento con tu equipo",
            Locale::En | Locale::Fr | Locale::Nl => "Share this document with your team",
        }
    }
}

#[test]
fn a_sentence_left_in_english_is_untranslated() {
    assert_eq!(
        findings::<Lazy>(),
        [
            Finding::Untranslated {
                key: "Sentence".to_owned(),
                locale: Locale::Fr
            },
            Finding::Untranslated {
                key: "Sentence".to_owned(),
                locale: Locale::Nl
            },
        ]
    );
}
