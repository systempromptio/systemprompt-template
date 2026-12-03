//! Adding an instance by its address: the kit's dialog with the address
//! field, validated as it is typed, and one line saying what the probe of
//! the address found. Connect is offered once the instance answered and
//! runs the browser sign-in; Cancel or Escape leaves.

use systemprompt_ui_components::dialog::{ActionKind, Dialog, DialogAction};
use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::indicators::{Spinner, SpinnerSize, StatusDot};
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, TextEdit, row};
use systemprompt_ui_components::typography;

use super::row::AccountsLook;
use super::words::AccountsWords as W;
use super::{AccountsIntent, AddProbe, InstancesHost, send, status};

/// Why a typed address cannot be probed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UrlProblem {
    Malformed,
    Insecure,
    Known,
}

// Why: the live check run on every keystroke, before any probe: nothing
// to say for an empty field, plain http only to this machine, and a host
// that reads as one. An address without a scheme is taken as https.
#[must_use]
pub fn url_problem(typed: &str) -> Option<UrlProblem> {
    let typed = typed.trim();
    if typed.is_empty() {
        return None;
    }
    let (scheme, rest) = typed.split_once("://").unwrap_or(("https", typed));
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let name = host.rsplit_once(':').map_or(host, |(name, _)| name);
    let local = matches!(name, "localhost" | "127.0.0.1" | "[::1]");
    let reads = !name.is_empty()
        && !name.contains(char::is_whitespace)
        && (local || (name.contains('.') && !name.starts_with('.') && !name.ends_with('.')));
    if !reads || !matches!(scheme.to_ascii_lowercase().as_str(), "http" | "https") {
        return Some(UrlProblem::Malformed);
    }
    (scheme.eq_ignore_ascii_case("http") && !local).then_some(UrlProblem::Insecure)
}

const fn problem(p: UrlProblem) -> W {
    match p {
        UrlProblem::Malformed => W::UrlMalformed,
        UrlProblem::Insecure => W::UrlInsecure,
        UrlProblem::Known => W::UrlKnown,
    }
}

fn found(look: AccountsLook<'_>, probe: &AddProbe) -> Option<El> {
    let (t, l) = (look.t, look.l);
    let (tone, words) = match probe {
        AddProbe::Idle | AddProbe::Invalid(_) => return None,
        AddProbe::Probing => (Tone::Neutral, W::ProbeChecking.text(l).to_owned()),
        AddProbe::Reachable { host } => (Tone::Success, W::ProbeFound.say(l, &[("host", host)])),
        AddProbe::Unreachable => (Tone::Danger, W::ProbeUnreachable.text(l).to_owned()),
        AddProbe::TooOld { version, needs } => (Tone::Danger, status::too_old(l, version, needs)),
        AddProbe::Refused => (Tone::Danger, W::ProbeRefused.text(l).to_owned()),
        AddProbe::Connecting => (Tone::Neutral, W::ProbeConnecting.text(l).to_owned()),
    };
    let busy = matches!(probe, AddProbe::Probing | AddProbe::Connecting);
    let mark = if busy {
        Spinner::new()
            .size(SpinnerSize::Small)
            .label(words.clone())
            .build(t)
    } else {
        StatusDot::new("add-probe-dot", tone, words.clone()).build(t)
    };
    Some(
        row()
            .key("add-probe")
            .role("status")
            .label(words.clone())
            .live_region(LiveRegion::Polite)
            .busy(busy)
            .w_full()
            .gap(t.layout.space.xs)
            .center_y()
            .child(mark)
            .child(typography::meta(t, look.size, words).wrap().a11y_hidden()),
    )
}

// Why: drawn while the page holds a probe; Connect waits for an instance
// that answered and is new.
pub(super) fn add_dialog<S: InstancesHost>(
    look: AccountsLook<'_>,
    (probe, url): (Option<&AddProbe>, &TextEdit),
    layer: &mut Vec<El>,
) {
    let Some(probe) = probe else {
        return;
    };
    let (t, l) = (look.t, look.l);
    let error = match probe {
        AddProbe::Invalid(p) => Some(problem(*p).text(l).to_owned()),
        _ => None,
    };
    let field = TextFieldProps::new("add-url", W::UrlField.text(l))
        .placeholder(W::UrlPlaceholder.text(l))
        .hint(W::UrlHint.text(l))
        .error(error)
        .autofocus()
        .disabled(*probe == AddProbe::Connecting)
        .view_with(
            t,
            url,
            |s: &mut S| &mut s.instances_edits().url,
            |input| {
                input
                    .on_change(|s: &mut S, _| send(s, AccountsIntent::UrlEdited))
                    .on_submit(|s: &mut S, _| send(s, AccountsIntent::Connect))
            },
        )
        .w_full();
    let mut dialog = Dialog::new(super::ADD_KEY, W::AddTitle.text(l))
        .open(true)
        .description(W::AddBody.text(l))
        .child(field);
    if let Some(line) = found(look, probe) {
        dialog = dialog.child(line);
    }
    let ready = matches!(probe, AddProbe::Reachable { .. });
    dialog
        .on_close(|s: &mut S| send(s, AccountsIntent::CloseAdd))
        .action(
            DialogAction::new("add-cancel", W::Cancel.text(l))
                .on_press(|s: &mut S| send(s, AccountsIntent::CloseAdd)),
        )
        .action(
            DialogAction::new("add-connect", W::Connect.text(l))
                .kind(ActionKind::Primary)
                .disabled(!ready && *probe != AddProbe::Connecting)
                .busy(*probe == AddProbe::Connecting)
                .on_press(|s: &mut S| send(s, AccountsIntent::Connect)),
        )
        .build(t, layer);
}
