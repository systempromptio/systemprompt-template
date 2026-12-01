// One test binary for the transcript and composer views, so the shared
// session host and fixture compile and link once and every part of them is
// used: each part's tests live in their own transcript_*.rs, composer_*.rs
// or conversation_*.rs file.

mod composer_keys;
mod composer_offers;
mod composer_states;
mod composer_suggest;
mod conv;
mod conversation_focus;
mod conversation_layout;
mod conversation_looks;
mod conversation_review;
mod transcript_intents;
mod transcript_scroll;
mod transcript_states;
