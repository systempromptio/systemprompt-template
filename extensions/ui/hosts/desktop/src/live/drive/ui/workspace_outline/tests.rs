//! The index of a Markdown document: its ATX and setext headings in
//! reading order without the marks they are written with, nothing inside a
//! fence, a rule after a blank line, and two headings of one text each
//! reachable on their own.

use systemprompt_ui_views::drive::workspace::DocBody;

use super::headings;

fn markdown(text: &str) -> DocBody {
    DocBody::Markdown(
        text.split("\n\n")
            .map(str::to_owned)
            .filter(|p| !p.trim().is_empty())
            .collect(),
    )
}

fn read(text: &str) -> Vec<(u8, String)> {
    headings(&markdown(text))
        .into_iter()
        .map(|h| (h.level, h.text))
        .collect()
}

#[test]
fn atx_and_setext_headings_come_in_reading_order_without_their_marks() {
    let text = "# Terms\n\nSome words.\n\nRenewal\n=======\n\n## Notice ##\n\nEnds\n----\n\n###### Deep\n\n#hashtag\n\n####### too many";
    assert_eq!(
        read(text),
        [
            (1, "Terms".to_owned()),
            (1, "Renewal".to_owned()),
            (2, "Notice".to_owned()),
            (2, "Ends".to_owned()),
            (6, "Deep".to_owned()),
        ]
    );
}

#[test]
fn a_closing_run_of_marks_counts_only_after_a_space() {
    assert_eq!(read("# C#"), [(1, "C#".to_owned())]);
    assert_eq!(read("# Name #"), [(1, "Name".to_owned())]);
    assert_eq!(
        read("#"),
        Vec::<(u8, String)>::new(),
        "marks with no words are no heading"
    );
}

#[test]
fn nothing_inside_a_fence_is_a_heading_and_a_rule_after_a_blank_line_is_not_one() {
    let text = "Intro\n\n```sh\n# not a heading\n\n# nor this\n```\n\n# Real\n\n---\n\n~~~\nTitle\n=====\n~~~";
    assert_eq!(read(text), [(1, "Real".to_owned())]);
}

#[test]
fn a_heading_after_a_closed_fence_is_found_again() {
    let text = "```\n# inside\n```\n# outside";
    assert_eq!(read(text), [(1, "outside".to_owned())]);
}

#[test]
fn two_headings_of_one_text_are_each_reachable_by_their_own_id() {
    let found = headings(&markdown("# Notes\n\nmiddle\n\n# Notes\nline\n## Notes"));
    let ids: Vec<&str> = found.iter().map(|h| h.id.0.as_str()).collect();
    assert_eq!(ids, ["0", "2", "2.1"]);
    let paragraphs: Vec<usize> = found.iter().map(|h| h.paragraph).collect();
    assert_eq!(paragraphs, [0, 2, 2]);
}

#[test]
fn a_document_that_is_not_text_has_no_index() {
    assert_eq!(headings(&DocBody::Unknown), Vec::new());
    assert_eq!(headings(&DocBody::Loading), Vec::new());
}
