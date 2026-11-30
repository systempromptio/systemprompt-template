// One test binary for the transcript views, so the shared host compiles and
// links once: each part's tests live in their own transcript_*.rs file.

mod conv;
mod transcript_intents;
mod transcript_motion;
mod transcript_scroll;
mod transcript_states;
