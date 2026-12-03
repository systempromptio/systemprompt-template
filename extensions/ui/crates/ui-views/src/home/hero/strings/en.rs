//! The welcome's words in English.

use super::HeroWords;

#[must_use]
pub(super) const fn text(key: HeroWords) -> &'static str {
    match key {
        HeroWords::Start => "Where do we [start]?",
        HeroWords::Hello => "Hi, [{{name}}]",
        HeroWords::Today => "What are we [working on] today?",
        HeroWords::Next => "What shall we [build] next?",
        HeroWords::Hands => "What’s [on your plate]?",
        HeroWords::Help => "How can I [lend a hand]?",
        HeroWords::Label => "Welcome",
        HeroWords::Compose => "Write a message",
    }
}
