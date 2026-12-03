use systemprompt_messaging::turns::{
    Line, agent_prompt, budget_after_turn, chain_trigger, continues_chain, mentioned_agents,
    next_speaker, reply_targets, spends_turns, truncate_chars, turn_budget_spent_already, unseen,
};
use systemprompt_messaging_wire::system::{AGENT_UNAVAILABLE, TURN_BUDGET_SPENT};
use systemprompt_messaging_wire::{AuthorKind, ConversationClass};

fn agents() -> Vec<String> {
    vec![
        "writer".to_owned(),
        "critic".to_owned(),
        "editor".to_owned(),
    ]
}

fn line(author: &str, kind: AuthorKind, body: &str) -> Line {
    Line {
        author_id: author.to_owned(),
        author_kind: kind,
        name: author.to_uppercase(),
        body: body.to_owned(),
    }
}

#[test]
fn an_agent_dm_answers_every_user_message() {
    let targets = reply_targets(
        ConversationClass::Agent,
        AuthorKind::User,
        "u1",
        "hello",
        &["writer".to_owned()],
    );
    assert_eq!(targets, ["writer"]);
}

#[test]
fn an_agent_dm_never_answers_an_agent_or_system_line() {
    let only = ["writer".to_owned()];
    assert!(
        reply_targets(
            ConversationClass::Agent,
            AuthorKind::Agent,
            "writer",
            "hi",
            &only
        )
        .is_empty()
    );
    assert!(
        reply_targets(
            ConversationClass::Agent,
            AuthorKind::System,
            "system",
            AGENT_UNAVAILABLE,
            &only
        )
        .is_empty()
    );
}

#[test]
fn a_group_answers_only_mentioned_agent_members() {
    let targets = reply_targets(
        ConversationClass::Group,
        AuthorKind::User,
        "u1",
        "@Critic and @nobody, look",
        &agents(),
    );
    assert_eq!(targets, ["critic"]);
    assert!(
        reply_targets(
            ConversationClass::Group,
            AuthorKind::User,
            "u1",
            "no mention",
            &agents()
        )
        .is_empty()
    );
}

#[test]
fn an_agent_in_a_group_does_not_trigger_another_agent() {
    assert!(
        reply_targets(
            ConversationClass::Group,
            AuthorKind::Agent,
            "writer",
            "@critic",
            &agents()
        )
        .is_empty()
    );
    assert!(!continues_chain(ConversationClass::Group));
    assert!(!continues_chain(ConversationClass::Agent));
    assert!(continues_chain(ConversationClass::AgentOnly));
}

#[test]
fn a_direct_conversation_has_no_targets() {
    assert!(
        reply_targets(
            ConversationClass::Direct,
            AuthorKind::User,
            "u1",
            "@writer",
            &agents()
        )
        .is_empty()
    );
}

#[test]
fn the_opening_message_goes_to_the_first_agent_in_rotation() {
    assert_eq!(
        next_speaker("u1", "start", &agents()).as_deref(),
        Some("critic")
    );
}

#[test]
fn round_robin_follows_the_sorted_names_and_wraps() {
    assert_eq!(
        next_speaker("critic", "done", &agents()).as_deref(),
        Some("editor")
    );
    assert_eq!(
        next_speaker("editor", "done", &agents()).as_deref(),
        Some("writer")
    );
    assert_eq!(
        next_speaker("writer", "done", &agents()).as_deref(),
        Some("critic")
    );
}

#[test]
fn a_mention_overrides_the_rotation_but_never_names_the_author() {
    assert_eq!(
        next_speaker("critic", "@writer your turn", &agents()).as_deref(),
        Some("writer")
    );
    assert_eq!(
        next_speaker("critic", "@critic again", &agents()).as_deref(),
        Some("editor")
    );
}

#[test]
fn a_lone_agent_does_not_answer_itself() {
    assert_eq!(next_speaker("writer", "done", &["writer".to_owned()]), None);
    assert_eq!(
        next_speaker("u1", "go", &["writer".to_owned()]).as_deref(),
        Some("writer")
    );
}

#[test]
fn mentions_are_case_insensitive_and_deduplicated() {
    assert_eq!(
        mentioned_agents("@WRITER @writer. @editor!", &agents()),
        ["editor", "writer"]
    );
}

#[test]
fn only_agent_only_conversations_spend_turns() {
    assert!(spends_turns(ConversationClass::AgentOnly));
    assert!(!spends_turns(ConversationClass::Agent));
    assert!(!spends_turns(ConversationClass::Group));
}

#[test]
fn a_turn_spends_one_until_the_budget_is_gone() {
    assert_eq!(budget_after_turn(8), Some(7));
    assert_eq!(budget_after_turn(1), Some(0));
    assert_eq!(budget_after_turn(0), None);
}

#[test]
fn the_spent_line_is_written_once() {
    let lines = [
        line("writer", AuthorKind::Agent, "x"),
        line("system", AuthorKind::System, TURN_BUDGET_SPENT),
    ];
    assert!(turn_budget_spent_already(&lines, TURN_BUDGET_SPENT));
    assert!(!turn_budget_spent_already(&lines[..1], TURN_BUDGET_SPENT));
}

#[test]
fn a_chain_resumes_from_the_last_non_system_line() {
    let lines = [
        line("writer", AuthorKind::Agent, "x"),
        line("system", AuthorKind::System, TURN_BUDGET_SPENT),
    ];
    assert_eq!(
        chain_trigger(&lines).map(|l| l.author_id.as_str()),
        Some("writer")
    );
}

#[test]
fn an_agent_is_sent_only_what_it_has_not_seen() {
    let earlier = [
        line("u1", AuthorKind::User, "a"),
        line("critic", AuthorKind::Agent, "b"),
        line("writer", AuthorKind::Agent, "c"),
    ];
    assert_eq!(unseen(&earlier, "critic").len(), 1);
    assert_eq!(unseen(&earlier, "editor").len(), 3);
}

#[test]
fn the_prompt_carries_a_bounded_transcript_with_names() {
    let earlier = [
        line("u1", AuthorKind::User, "first"),
        line("system", AuthorKind::System, AGENT_UNAVAILABLE),
    ];
    let trigger = line("critic", AuthorKind::Agent, "now");
    let prompt = agent_prompt(&earlier, &trigger, 4000);
    assert!(prompt.contains("U1: first"));
    assert!(!prompt.contains(AGENT_UNAVAILABLE));
    assert!(prompt.ends_with("CRITIC: now"));
    assert_eq!(agent_prompt(&earlier, &trigger, 3), "now");
    assert_eq!(agent_prompt(&[], &trigger, 4000), "now");
}

#[test]
fn a_long_reply_is_cut_on_a_char_boundary() {
    assert_eq!(truncate_chars("héllo", 2), "hé");
    assert_eq!(truncate_chars("ok", 10), "ok");
}
