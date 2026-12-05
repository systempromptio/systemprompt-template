// The sentence the agent is told after an edit lands, in every language.

use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_sections::artifact::{EditNote, tell_text};

fn ticked(title: &str) -> EditNote {
    EditNote::Ticked {
        title: title.into(),
    }
}

#[test]
fn every_language_names_the_title_the_version_and_the_edit() {
    for locale in [Locale::En, Locale::Es, Locale::Fr, Locale::Nl] {
        let said = tell_text(locale, "Plan", 3, &[ticked("Ship")]);
        assert!(
            said.contains("Plan") && said.contains('3') && said.contains("Ship"),
            "{said}"
        );
        assert!(!said.contains("{{"), "{said}");
    }
}

#[test]
fn the_first_three_notes_are_named_and_the_rest_counted() {
    let notes: Vec<EditNote> = ["a", "b", "c", "d", "e"]
        .iter()
        .map(|t| ticked(t))
        .collect();
    let said = tell_text(Locale::En, "Plan", 2, &notes);
    assert!(said.contains("“c”") && !said.contains("“d”"), "{said}");
    assert!(said.contains("and 2 more"), "{said}");
    for locale in [Locale::Es, Locale::Fr, Locale::Nl] {
        let said = tell_text(locale, "Plan", 2, &notes);
        assert!(
            said.contains('2') && !said.contains("“d”") && !said.contains("{{"),
            "{said}"
        );
    }
}

#[test]
fn every_note_reads_without_a_placeholder() {
    let notes = [
        EditNote::Unticked { title: "a".into() },
        EditNote::Renamed {
            from: "a".into(),
            to: "b".into(),
        },
        EditNote::Added { title: "a".into() },
        EditNote::Removed { title: "a".into() },
        EditNote::Cell {
            row: "EU".into(),
            column: "Revenue".into(),
            value: "9".into(),
        },
        EditNote::RowAdded,
        EditNote::RowRemoved { row: "EU".into() },
        EditNote::Text,
        EditNote::Restored { version: 1 },
    ];
    for locale in [Locale::En, Locale::Es, Locale::Fr, Locale::Nl] {
        for note in &notes {
            let said = tell_text(locale, "T", 1, std::slice::from_ref(note));
            assert!(!said.contains("{{"), "{said}");
        }
    }
    assert_eq!(
        tell_text(Locale::En, "T", 1, &[]),
        "I edited “T” (version 1)."
    );
}
