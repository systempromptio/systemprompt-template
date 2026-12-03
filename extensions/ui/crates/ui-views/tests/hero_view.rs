// The new session's welcome: the mark over one phrase at every size and
// scheme, the phrase picked never twice running, the greeting only with a
// name, and the accented words cut out in every language.

use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::theme::Embedded;
use systemprompt_ui_views::components::theme::rune::{Cx, El};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::home::hero::{
    HERO_KEY, HERO_MARK_KEY, HERO_PHRASE_KEY, HeroIntent, HeroPhrase, HeroState, first_name, hero,
    hero_bindings_in, pick, plain, segments,
};

use crate::views_support::{assert_state, assert_still, find, has, matrix, run, sizes, tokens};

struct HeroHost {
    brand: Embedded,
    dark: bool,
    size: SizeClass,
    state: HeroState,
}

fn view(host: &HeroHost, _: &mut Cx<HeroHost>) -> El {
    hero(tokens(host.brand, host.dark), &host.state, host.size)
}

const LOCALES: [Locale; 4] = [Locale::En, Locale::Es, Locale::Fr, Locale::Nl];

#[test]
fn hero_draws_the_mark_over_a_heading_at_every_size_and_scheme() {
    for (brand, dark) in matrix() {
        for (size, window) in sizes() {
            for locale in LOCALES {
                let state = HeroState {
                    locale,
                    phrase: HeroPhrase::Hello,
                    name: Some("Ana".to_owned()),
                };
                let host = HeroHost {
                    brand,
                    dark,
                    size,
                    state,
                };
                let rt = run(host, view, window, dark);
                assert_still(&rt);
                assert_state(&rt, size);
                assert!(has(&rt, HERO_KEY) && has(&rt, HERO_MARK_KEY));
                let heading = find(&rt, HERO_PHRASE_KEY);
                assert_eq!(heading.role, "heading");
                assert_eq!(heading.level, Some(1));
                assert!(heading.label.unwrap_or_default().contains("Ana"));
            }
        }
    }
}

#[test]
fn hero_never_picks_the_last_phrase_nor_greets_without_a_name() {
    for step in 0..100 {
        let random = f64::from(step) / 100.0;
        for last in HeroPhrase::ALL {
            let picked = pick(Some(last), random, false);
            assert_ne!(picked, last);
            assert_ne!(picked, HeroPhrase::Hello);
        }
    }
    let named: Vec<HeroPhrase> = (0..100)
        .map(|step| pick(None, f64::from(step) / 100.0, true))
        .collect();
    for phrase in HeroPhrase::ALL {
        assert!(named.contains(&phrase), "{phrase:?} is reachable");
    }
}

#[test]
fn hero_first_name_is_the_first_word_and_never_an_email() {
    assert_eq!(first_name(Some("Ana García López")), Some("Ana"));
    assert_eq!(first_name(Some("  Bo ")), Some("Bo"));
    assert_eq!(first_name(Some("ana@acme.io")), None);
    assert_eq!(first_name(Some("   ")), None);
    assert_eq!(first_name(None), None);
}

#[test]
fn hero_segments_mark_the_accented_words_in_every_language() {
    let hello = segments(Locale::En, HeroPhrase::Hello, Some("Ana"));
    assert_eq!(plain(&hello), "Hi, Ana");
    assert!(hello.iter().any(|s| s.mark && s.text == "Ana"));
    for locale in LOCALES {
        for phrase in HeroPhrase::ALL {
            let runs = segments(locale, phrase, Some("Ana"));
            assert!(runs.iter().any(|s| s.mark), "{locale:?} {phrase:?}");
            assert!(
                !plain(&runs).contains(['[', ']', '{']),
                "{locale:?} {phrase:?}"
            );
        }
    }
    let fr = plain(&segments(Locale::Fr, HeroPhrase::Start, None));
    assert!(fr.ends_with("\u{202f}?"), "{fr}");
}

#[test]
fn hero_compose_is_bound_in_every_language() {
    for locale in LOCALES {
        let table = hero_bindings_in(locale);
        assert!(
            table
                .iter()
                .any(|b| b.intent(None) == Some(HeroIntent::Compose))
        );
    }
}
