//! The `work` extension: what each chat session is working on in the
//! working pane.
//!
//! [`WorkBindings`] holds one [`WorkContext`] per engine session; the shell
//! sets it with [`bind_work`] when the person opens or closes a subject
//! beside the chat. [`WorkExtension`] provides the bindings, where the
//! Drive's tools find them; its engine half tells the agent what the session
//! is bound to in a "Working on" prompt section, beside the engine's todo,
//! artifact and question tools. The extension is required and reaches no
//! instance.
//!
//! [`WorkContext`]: crate::work::model::WorkContext
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

mod bindings;
mod engine;
mod extension;
pub mod model;
mod render;

pub use bindings::{WorkBindings, bind_work};
pub use engine::WorkEngine;
pub use extension::WorkExtension;
pub use render::{HEADING, work_section, work_text};
