use systemprompt::identifiers::UserId;
use systemprompt_messaging::rules::{
    access, agent_dm_key, agent_matches, author_kind_of, author_kind_str, card_kind_of,
    card_kind_str, card_of, checked_card, conversation_class, dm_key, effective_visibility,
    is_agent_only, post_body, refilled_turns, visibility_of, visibility_str,
};
use systemprompt_messaging_wire::system::{DEFAULT_TURN_BUDGET, MAX_TURN_BUDGET};
use systemprompt_messaging_wire::{
    Access, AuthorKind, Card, CardKind, ConversationClass, ConversationKind, MemberKind, Visibility,
};

const USER: MemberKind = MemberKind::User;
const AGENT: MemberKind = MemberKind::Agent;

fn card(kind: CardKind, id: &str, title: &str) -> Card {
    Card {
        kind,
        id: id.to_owned(),
        title: title.to_owned(),
    }
}

#[test]
fn a_dm_of_two_people_is_direct() {
    assert_eq!(conversation_class(ConversationKind::Dm, &[USER, USER]), ConversationClass::Direct);
}

#[test]
fn a_dm_with_an_agent_is_agent() {
    assert_eq!(conversation_class(ConversationKind::Dm, &[USER, AGENT]), ConversationClass::Agent);
}

#[test]
fn a_channel_with_a_person_is_a_group() {
    assert_eq!(conversation_class(ConversationKind::Channel, &[USER]), ConversationClass::Group);
    assert_eq!(
        conversation_class(ConversationKind::Channel, &[USER, AGENT]),
        ConversationClass::Group
    );
}

#[test]
fn a_channel_of_agents_only_is_agent_only_and_public() {
    let class = conversation_class(ConversationKind::Channel, &[AGENT, AGENT]);
    assert_eq!(class, ConversationClass::AgentOnly);
    assert_eq!(effective_visibility(class, Visibility::Private), Visibility::Public);
    assert_eq!(
        effective_visibility(ConversationClass::Group, Visibility::Private),
        Visibility::Private
    );
}

#[test]
fn a_member_always_has_member_access() {
    assert_eq!(
        access(true, ConversationKind::Dm, Visibility::Private, &[USER, USER]),
        Some(Access::Member)
    );
}

#[test]
fn a_public_channel_is_readable_without_membership() {
    assert_eq!(
        access(false, ConversationKind::Channel, Visibility::Public, &[USER]),
        Some(Access::Reader)
    );
}

#[test]
fn a_private_channel_and_a_dm_are_hidden_from_non_members() {
    assert_eq!(access(false, ConversationKind::Channel, Visibility::Private, &[USER]), None);
    assert_eq!(access(false, ConversationKind::Dm, Visibility::Public, &[USER, AGENT]), None);
}

#[test]
fn an_agent_only_conversation_is_readable_even_when_stored_private() {
    assert_eq!(
        access(false, ConversationKind::Channel, Visibility::Private, &[AGENT]),
        Some(Access::Reader)
    );
}

#[test]
fn an_emptied_private_channel_is_hidden() {
    assert_eq!(access(false, ConversationKind::Channel, Visibility::Private, &[]), None);
}

#[test]
fn a_person_dm_key_is_the_sorted_pair() {
    let a = UserId::new("alice");
    let b = UserId::new("bob");
    assert_eq!(dm_key(&a, &b), "alice|bob");
    assert_eq!(dm_key(&b, &a), "alice|bob");
}

#[test]
fn an_agent_dm_key_names_the_person_and_the_agent() {
    assert_eq!(agent_dm_key(&UserId::new("alice"), "helper"), "alice|agent:helper");
    assert_ne!(agent_dm_key(&UserId::new("alice"), "bob"), dm_key(&UserId::new("alice"), &UserId::new("bob")));
}

#[test]
fn a_channel_of_only_agents_is_agent_only() {
    let me = UserId::new("me");
    assert!(is_agent_only(&me, &[], &["helper".to_owned()]));
    assert!(is_agent_only(&me, std::slice::from_ref(&me), &["helper".to_owned()]));
    assert!(!is_agent_only(&me, &[UserId::new("bob")], &["helper".to_owned()]));
    assert!(!is_agent_only(&me, &[], &[]));
}

#[test]
fn a_refill_is_clamped_to_the_budget() {
    assert_eq!(refilled_turns(None), DEFAULT_TURN_BUDGET);
    assert_eq!(refilled_turns(Some(0)), 1);
    assert_eq!(refilled_turns(Some(500)), MAX_TURN_BUDGET);
    assert_eq!(refilled_turns(Some(5)), 5);
}

#[test]
fn a_card_is_trimmed_and_kept() {
    let checked = checked_card(Some(&card(CardKind::Document, " doc-1 ", " Plan ")));
    assert!(checked.is_ok_and(|c| c == Some(card(CardKind::Document, "doc-1", "Plan"))));
    assert!(checked_card(None).is_ok_and(|c| c.is_none()));
}

#[test]
fn a_card_needs_an_id_and_a_title_within_their_caps() {
    assert!(checked_card(Some(&card(CardKind::Session, "", "Title"))).is_err());
    assert!(checked_card(Some(&card(CardKind::Session, "s1", "   "))).is_err());
    let long = "x".repeat(201);
    assert!(checked_card(Some(&card(CardKind::Approval, &long, "Title"))).is_err());
    assert!(checked_card(Some(&card(CardKind::Approval, "a1", &long))).is_err());
}

#[test]
fn an_empty_body_with_a_card_takes_the_card_title() {
    let c = card(CardKind::Session, "s1", "Release review");
    assert!(post_body("  ", Some(&c)).is_ok_and(|body| body == "Release review"));
    assert!(post_body("look", Some(&c)).is_ok_and(|body| body == "look"));
    assert!(post_body("", None).is_err());
}

#[test]
fn stored_kinds_round_trip() {
    for kind in [CardKind::Session, CardKind::Document, CardKind::Approval] {
        assert_eq!(card_kind_of(card_kind_str(kind)), Some(kind));
    }
    for kind in [AuthorKind::User, AuthorKind::Agent, AuthorKind::System] {
        assert_eq!(author_kind_of(author_kind_str(kind)), kind);
    }
    for visibility in [Visibility::Public, Visibility::Private] {
        assert_eq!(visibility_of(visibility_str(visibility)), visibility);
    }
}

#[test]
fn a_card_is_read_only_when_every_column_is_set() {
    assert!(card_of(Some("document"), Some("d1".to_owned()), Some("Doc".to_owned())).is_some());
    assert!(card_of(Some("document"), None, Some("Doc".to_owned())).is_none());
    assert!(card_of(None, None, None).is_none());
    assert!(card_of(Some("other"), Some("d1".to_owned()), Some("Doc".to_owned())).is_none());
}

#[test]
fn an_agent_matches_by_name_or_display_name() {
    assert!(agent_matches("", "helper", "Helper"));
    assert!(agent_matches("HEL", "helper", "Assistant"));
    assert!(agent_matches("assist", "helper", "Assistant"));
    assert!(!agent_matches("sales", "helper", "Assistant"));
}
