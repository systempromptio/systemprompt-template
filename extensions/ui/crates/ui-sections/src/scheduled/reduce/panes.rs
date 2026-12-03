//! The routine form and the credentials pane as pages of the section: the
//! form opened by the host's answer, its save and close, the pane's save,
//! revoke and grant, and the page Back leaves for.

use chrono::{DateTime, Utc};

use super::super::credentials::{
    CredentialHealth, CredentialsHost, CredentialsLoad, CredentialsPane, CredentialsRequest,
    GrantTarget, HeldCredential,
};
use super::super::form::{
    CloudFarm, FormChoices, FormCredential, RoutineForm, RoutineFormHost, RoutineFormRequest,
};
use super::super::port::{ScheduledPort, ScheduledRequest};
use super::super::problem::ScheduledProblem;
use super::super::state::{ScheduledPage, ScheduledState};
use super::edits::send;
use crate::row::RowRef;

// Why: the zone of the form a stray intent finds missing; the host's own
// form replaces it as it opens.
const ZONE: &str = "UTC";

// Why: Back leaves the page in hand for the one under it: the credentials
// pane for the form that opened it, the form for its routine or the list.
pub(super) fn back(s: &mut ScheduledState) {
    s.page = match s.page {
        ScheduledPage::Credentials if s.form.is_some() => ScheduledPage::Form,
        ScheduledPage::Form => {
            s.form = None;
            s.editing
                .take()
                .map_or(ScheduledPage::List, ScheduledPage::Detail)
        },
        _ => ScheduledPage::List,
    };
}

// Why: the form the host built, shown; the credentials it offers are read
// again as it opens.
pub(super) fn compose<P: ScheduledPort>(
    port: &mut P,
    editing: Option<RowRef>,
    mut form: RoutineForm,
) {
    let s = port.scheduled();
    form.locale = s.locale;
    s.form = Some(form);
    s.editing = editing;
    s.saving = None;
    s.page = ScheduledPage::Form;
    port.request(ScheduledRequest::Credentials);
}

// Why: the open form offers the credentials the pane lists that a person
// holds, each still attached if the form had it attached.
fn refresh_choices(s: &mut ScheduledState) {
    let Some(form) = s.form.as_mut() else {
        return;
    };
    let attached = form.draft().credentials;
    form.choices.credentials = s
        .credentials
        .items
        .iter()
        .filter(|held| !held.managed)
        .map(|held| FormCredential {
            name: held.name.clone(),
            kind: held.kind,
            health: CredentialHealth::Ready,
            attached: attached.contains(&held.name),
        })
        .collect();
    form.choices.cloud = s.cloud.clone();
}

fn grant_targets(s: &mut ScheduledState) {
    s.credentials.routines = s
        .shown()
        .into_iter()
        .map(|row| GrantTarget {
            id: row.id,
            name: row.name,
        })
        .collect();
}

pub(super) fn listed(s: &mut ScheduledState, held: Vec<HeldCredential>) {
    s.cloud = CloudFarm::Available;
    s.credentials.load = CredentialsLoad::Ready;
    s.credentials.items = held;
    grant_targets(s);
    refresh_choices(s);
}

// Why: a failure leaves the pane saying why, and the form's cloud choice
// unavailable for the same reason.
pub(super) fn credentials_refused(s: &mut ScheduledState, problem: ScheduledProblem) {
    let reason = problem.text(s.locale);
    s.cloud = CloudFarm::Unavailable {
        reason: reason.clone(),
    };
    s.credentials.load = match problem {
        ScheduledProblem::Unreachable => CredentialsLoad::Offline,
        ScheduledProblem::Withheld { .. } => CredentialsLoad::Refused { reason },
        _ => CredentialsLoad::Failed { cause: reason },
    };
    grant_targets(s);
    refresh_choices(s);
}

fn form_request<P: ScheduledPort>(port: &mut P, request: RoutineFormRequest) {
    match request {
        // Why: the save is marked in flight before it is asked, since a host
        // may refuse it from inside the request.
        RoutineFormRequest::Save(draft) => {
            let s = port.scheduled();
            let ticket = s.ticket();
            s.saving = Some(ticket);
            let editing = s.editing.clone();
            port.request(ScheduledRequest::Save {
                ticket,
                editing,
                draft,
            });
        },
        RoutineFormRequest::Close => back(port.scheduled()),
        RoutineFormRequest::ManageCredentials => {
            let s = port.scheduled();
            s.page = ScheduledPage::Credentials;
            s.credentials.locale = s.locale;
            port.request(ScheduledRequest::Credentials);
        },
        RoutineFormRequest::Retry => port.request(ScheduledRequest::Credentials),
    }
}

fn credentials_request<P: ScheduledPort>(port: &mut P, request: CredentialsRequest) {
    match request {
        CredentialsRequest::Save {
            kind,
            name,
            secret,
            replace,
        } => port.request(ScheduledRequest::SaveCredential {
            kind,
            name,
            secret,
            replace,
        }),
        CredentialsRequest::Revoke(at) => port.request(ScheduledRequest::Revoke(at)),
        CredentialsRequest::Grant {
            credential,
            routine,
        } => {
            send(port, None, |ticket| ScheduledRequest::Grant {
                ticket,
                credential,
                routine,
            });
        },
        CredentialsRequest::Retry => port.request(ScheduledRequest::Credentials),
    }
}

// Why: a host that serves Scheduled serves its form and its credentials
// pane by that alone: both are pages of the one section.
impl<P: ScheduledPort + 'static> RoutineFormHost for P {
    fn routine_form(&mut self) -> &mut RoutineForm {
        self.scheduled().form.get_or_insert_with(|| {
            RoutineForm::create(FormChoices::default(), ZONE, DateTime::<Utc>::UNIX_EPOCH, 0)
        })
    }

    fn routine_form_request(&mut self, request: RoutineFormRequest) {
        form_request(self, request);
    }
}

impl<P: ScheduledPort + 'static> CredentialsHost for P {
    fn credentials_pane(&mut self) -> &mut CredentialsPane {
        &mut self.scheduled().credentials
    }

    fn credentials_request(&mut self, request: CredentialsRequest) {
        credentials_request(self, request);
    }
}
