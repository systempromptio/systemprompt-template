//! The composer's submission: a prompt, its attachments, the form it submits
//! and the delivery it asks for. Classifying it and routing it stay in
//! `systemprompt_harness::client::screen::composer`.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use systemprompt_models::session::FormSubmission;
use systemprompt_models::session::run::{AttachmentInput, Delivery};

/// A prompt as the composer submits it. `form` carries the values of a form
/// artifact the person submitted from the working pane, as data.
#[derive(Debug, Clone, PartialEq)]
pub struct Submission {
    pub text: String,
    pub attachments: Vec<AttachmentInput>,
    pub delivery: Delivery,
    pub form: Option<FormSubmission>,
}

impl Submission {
    pub fn text(text: impl Into<String>, delivery: Delivery) -> Self {
        Self {
            text: text.into(),
            attachments: Vec::new(),
            delivery,
            form: None,
        }
    }

    #[must_use]
    pub const fn form(form: FormSubmission, delivery: Delivery) -> Self {
        Self {
            text: String::new(),
            attachments: Vec::new(),
            delivery,
            form: Some(form),
        }
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.text.trim().is_empty() && self.attachments.is_empty() && self.form.is_none()
    }
}
