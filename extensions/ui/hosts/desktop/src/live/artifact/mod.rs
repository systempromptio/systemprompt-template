//! The artifacts the agent makes in the open session, drawn inline in the
//! transcript: the desktop's side of the artifact section.
//!
//! [`port`] lends the section the transcript's artifact state and carries its
//! requests to the store, the pane, the clipboard and the session, and mirrors
//! what the working pane holds; [`convert`] turns core's records into the
//! section's bodies and a form's values back into core's cells.

pub(crate) mod back;
pub(crate) mod convert;
pub(crate) mod kept;
pub(crate) mod port;
pub(crate) mod reveal;
pub(crate) mod tell;
pub(crate) mod write;

pub(crate) use port::{
    dispatch_artifact, mirror_forget, mirror_held, mirror_hold, mirror_reset, mirror_sent,
    note_rows,
};
