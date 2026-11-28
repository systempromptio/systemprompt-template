//! What a link asked for that a view picks up once it can: a composer picker
//! or a revert confirmation to open, and the instance the sign-in gate checks.
//!
//! A launch applies its links before the window exists, so a request waits
//! here until the frame, the composer or the session's transcript is ready to
//! take it.

use std::num::NonZeroUsize;

use systemprompt_engine::store::SessionId;

use crate::app::deeplink::{Link, Picker};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LinkedControl {
    Picker(Picker),
    Revert {
        session: SessionId,
        prompt: Option<NonZeroUsize>,
    },
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LinkedRequests {
    control: Option<LinkedControl>,
    instance: Option<String>,
}

impl LinkedRequests {
    pub fn record(&mut self, link: &Link) -> bool {
        match link {
            Link::OpenPicker { picker } => self.control = Some(LinkedControl::Picker(*picker)),
            Link::ConfirmRevert { session, prompt } => {
                self.control = Some(LinkedControl::Revert {
                    session: session.clone(),
                    prompt: *prompt,
                });
            },
            Link::SignIn { instance } => self.instance = Some(instance.clone()),
            _ => return false,
        }
        true
    }

    pub const fn control(&self) -> Option<&LinkedControl> {
        self.control.as_ref()
    }

    pub const fn take_control(&mut self) -> Option<LinkedControl> {
        self.control.take()
    }

    pub fn instance(&self) -> Option<&str> {
        self.instance.as_deref()
    }
}
