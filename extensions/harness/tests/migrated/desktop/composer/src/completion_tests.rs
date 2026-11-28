//! The composer's completion lists: where a mention is written and how
//! commands are ranked.

use systemprompt_engine::run::CommandInfo;
use systemprompt_harness_views::composer::popup::{
    Trigger, command_items, insert_mention, trigger,
};

#[test]
fn completing_a_mention_after_wide_characters_replaces_only_the_typed_mention() {
    let text = "日本語 🎉\tsee @ma tail";
    let start = text.find('@').unwrap_or_default();
    let cursor = start + "@ma".len();
    assert_eq!(
        trigger(text, cursor),
        Some(Trigger::Mention {
            start,
            query: "ma".to_owned()
        })
    );
    let (written, caret) = insert_mention(text, start, cursor, "src/main.rs");
    assert_eq!(written, "日本語 🎉\tsee @src/main.rs  tail");
    assert_eq!(&written[..caret], "日本語 🎉\tsee @src/main.rs ");
}

#[test]
fn a_trigger_followed_by_whitespace_opens_no_list() {
    assert_eq!(trigger("look @ ", 7), None);
    assert_eq!(trigger("/ ", 2), None);
}

#[test]
fn commands_rank_prefix_matches_first_and_ties_by_name() {
    let command = |name: &str| CommandInfo {
        name: name.to_owned(),
        description: None,
        builtin: false,
    };
    let commands = [
        command("recompact"),
        command("compare"),
        command("compact"),
        command("models"),
    ];
    let names: Vec<String> = command_items("comp", &commands)
        .into_iter()
        .map(|item| item.value)
        .collect();
    assert_eq!(names, ["compact", "compare", "recompact"]);
}
