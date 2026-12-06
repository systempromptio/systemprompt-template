// How a plan reads in numbers, as DynWork's look cases have it: the
// progress over its phases with one segment each, a result's excerpt
// without the runner's Blocked section, how long a phase took and the
// round it is in, in each language.

use systemprompt_ui_views::components::chip::ChipTone;
use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::plans::{
    PlanStepStatus as P, duration_words, excerpt_of, progress_of, progress_words, round_words,
};

#[test]
fn plans_progress_counts_done_of_those_to_do_with_one_segment_each() {
    let progress = progress_of(&[P::Done, P::Running, P::Cancelled, P::Blocked, P::Skipped]);
    assert_eq!(
        (progress.done, progress.total, progress.percent),
        (1, 3, 33)
    );
    let tones: Vec<ChipTone> = progress.segments.iter().map(|(_, tone)| *tone).collect();
    assert_eq!(
        tones,
        vec![
            ChipTone::Success,
            ChipTone::Info,
            ChipTone::Neutral,
            ChipTone::Danger,
            ChipTone::Neutral,
        ]
    );
    assert_eq!(
        progress_of(&[P::Cancelled]).percent,
        0,
        "nothing to do is 0%"
    );
}

#[test]
fn plans_progress_names_what_it_leaves_out() {
    let one = progress_of(&[P::Cancelled]);
    assert_eq!(
        progress_words(&one, Locale::En),
        "0 of 0 phases, 1 cancelled"
    );
    let many = progress_of(&[P::Done, P::Cancelled, P::Cancelled, P::Skipped]);
    assert_eq!(
        progress_words(&many, Locale::En),
        "1 of 1 phases, 2 cancelled, 1 skipped"
    );
    let plain = progress_of(&[P::Done, P::Pending]);
    assert_eq!(progress_words(&plain, Locale::En), "1 of 2 phases");
}

#[test]
fn plans_a_result_loses_the_runners_blocked_section() {
    let result = excerpt_of(
        "Wrote the tests.\n\n<!-- dynwork:blocked -->\n## Blocked\n\nthe check ran no tests\n",
    );
    assert_eq!(result.whole, "Wrote the tests.");
    assert_eq!(result.short, None);
    assert_eq!(
        excerpt_of("Done.\n\n## Blocked\n\nthe check failed").whole,
        "Done."
    );
    assert!(
        excerpt_of("## Blocked\n\nI was stuck\n\n## Then\n\nfixed")
            .whole
            .contains("fixed"),
        "a Blocked section the agent wrote mid-text is its own"
    );
}

#[test]
fn plans_a_long_result_shows_its_first_lines_and_closes_a_cut_code_block() {
    let mut lines = vec!["Summary".to_owned(), String::new(), "```".to_owned()];
    lines.extend((0..20).map(|i| format!("line {i}")));
    lines.push("```".to_owned());
    lines.push("end".to_owned());
    let body = lines.join("\n");
    let result = excerpt_of(&body);
    assert_eq!(result.whole, body);
    let short = result.short.unwrap_or_default();
    let cut: Vec<&str> = short.split('\n').collect();
    assert_eq!(cut[..4], ["Summary", "", "```", "line 0"]);
    assert_eq!(cut.len(), 5);
    assert_eq!(cut.last().copied(), Some("```"));
    assert_eq!(
        excerpt_of("one\ntwo").short,
        None,
        "a short result is whole"
    );
    let paragraph = "word ".repeat(200);
    let cut = excerpt_of(&paragraph).short.unwrap_or_default();
    assert!(cut.ends_with('\u{2026}') && cut.chars().count() <= 401);
}

#[test]
fn plans_a_phase_says_how_long_it_took_once_it_ended() {
    let l = Locale::En;
    assert_eq!(
        duration_words(P::Done, Some(31), l).as_deref(),
        Some("31 min")
    );
    assert_eq!(
        duration_words(P::Done, Some(0), l).as_deref(),
        Some("under a minute")
    );
    assert_eq!(
        duration_words(P::Done, Some(125), l).as_deref(),
        Some("2 h 5 min")
    );
    assert_eq!(duration_words(P::Done, None, l), None);
    assert_eq!(
        duration_words(P::Running, Some(5), l),
        None,
        "not while it works"
    );
    assert_eq!(
        duration_words(P::Done, Some(125), Locale::Nl).as_deref(),
        Some("2 u 5 min")
    );
}

#[test]
fn plans_a_phase_says_its_round_only_once_there_was_another() {
    let l = Locale::En;
    assert_eq!(round_words(Some(1), Some(2), l), None);
    assert_eq!(round_words(None, Some(2), l), None);
    assert_eq!(
        round_words(Some(2), Some(2), l).as_deref(),
        Some("round 2 of 2")
    );
    assert_eq!(round_words(Some(2), None, l).as_deref(), Some("round 2"));
    assert_eq!(
        round_words(Some(3), None, Locale::Fr).as_deref(),
        Some("tour 3")
    );
}
