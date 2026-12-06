// The welcome's typing schedule: seeded and repeatable, never past its
// longest run, marks kept on partly typed text, chars not bytes, and the
// cursor where the untyped text begins.

use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::home::hero::typing::{
    CHAR_MS, MAX_MS, START_MS, Speed, TypedRun, count, done, duration, runs, schedule, visible,
};
use systemprompt_ui_views::home::hero::{HeroPhrase, HeroSegment, plain, segments};

fn seg(text: &str, mark: bool) -> HeroSegment {
    HeroSegment {
        text: text.to_owned(),
        mark,
    }
}

fn speed() -> Speed {
    Speed::seeded(7)
}

#[test]
fn the_same_seed_gives_the_same_schedule() {
    let s = [seg("What are we building", false), seg(" today", true)];
    assert_eq!(schedule(&s, speed()), schedule(&s, speed()));
    assert_ne!(schedule(&s, speed()), schedule(&s, Speed::seeded(8)));
}

#[test]
fn the_last_end_is_at_most_start_plus_the_longest_run() {
    for seed in 0..50 {
        let s = [seg("A short one", false)];
        let ends = schedule(&s, Speed::seeded(seed));
        let last = ends.last().copied().unwrap_or_default();
        assert!(last <= START_MS + MAX_MS, "{last}");
        assert!(ends.windows(2).all(|w| w[0] < w[1]));
        assert!(ends[0] > START_MS);
    }
}

#[test]
fn a_long_phrase_is_compressed_to_the_longest_run() {
    let long = [seg(&"x".repeat(200), false)];
    let last = duration(&long, speed());
    assert!(last <= START_MS + MAX_MS);
    assert!(last > START_MS + MAX_MS - 1.0);
    let step = schedule(&long, speed());
    assert!(step[1] - step[0] < CHAR_MS);
}

#[test]
fn a_short_phrase_keeps_its_natural_pace() {
    let short = [seg("Hi", false)];
    assert!(duration(&short, speed()) < CHAR_MS.mul_add(3.0, START_MS));
}

#[test]
fn count_runs_from_nothing_to_every_char() {
    let s = [seg("Hello ", false), seg("there", true)];
    assert_eq!(count(&s, 0.0, speed()), 0);
    assert_eq!(count(&s, duration(&s, speed()), speed()), 11);
    assert!(done(&s, duration(&s, speed()), speed()));
    assert!(!done(&s, 0.0, speed()));
}

#[test]
fn a_mark_stays_on_partly_typed_text() {
    let s = [seg("Hello ", false), seg("there", true)];
    let part = runs(&s, 8);
    assert_eq!(
        part,
        vec![
            TypedRun::Text {
                text: "Hello ".into(),
                mark: false,
                typed: true
            },
            TypedRun::Text {
                text: "th".into(),
                mark: true,
                typed: true
            },
            TypedRun::Cursor,
            TypedRun::Text {
                text: "ere".into(),
                mark: true,
                typed: false
            },
        ]
    );
}

#[test]
fn the_cursor_sits_after_the_last_typed_char() {
    let s = [seg("ab", false), seg("cd", true)];
    assert_eq!(runs(&s, 0)[0], TypedRun::Cursor);
    assert_eq!(runs(&s, 4).last(), Some(&TypedRun::Cursor));
    let two = runs(&s, 2);
    assert_eq!(two[1], TypedRun::Cursor);
}

#[test]
fn visible_leaves_out_what_is_not_typed() {
    let s = [seg("ab", false), seg("cd", true)];
    let ms = schedule(&s, speed())[2];
    assert_eq!(
        visible(&s, ms, speed()),
        vec![seg("ab", false), seg("c", true)]
    );
    assert_eq!(visible(&s, 0.0, speed()), Vec::new());
}

#[test]
fn multibyte_letters_count_as_one_char_in_es_and_fr() {
    for locale in [Locale::Es, Locale::Fr] {
        for phrase in HeroPhrase::ALL {
            let s = segments(locale, phrase, Some("Zoé"));
            let whole = plain(&s);
            assert_eq!(schedule(&s, speed()).len(), whole.chars().count());
            for shown in 0..=whole.chars().count() {
                let typed: String = visible_text(&s, shown);
                assert_eq!(typed, whole.chars().take(shown).collect::<String>());
            }
        }
    }
}

fn visible_text(s: &[HeroSegment], shown: usize) -> String {
    runs(s, shown)
        .into_iter()
        .filter_map(|r| match r {
            TypedRun::Text {
                text, typed: true, ..
            } => Some(text),
            _ => None,
        })
        .collect()
}

#[test]
fn an_empty_phrase_is_done_at_the_start() {
    assert_eq!(duration(&[], speed()), START_MS);
    assert_eq!(runs(&[], 0), vec![TypedRun::Cursor]);
}
