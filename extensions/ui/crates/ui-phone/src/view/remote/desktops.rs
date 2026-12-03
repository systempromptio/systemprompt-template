//! The paired desktops: each with its presence and when it was last seen,
//! opened with a press, renamed in place, and unpaired after a confirm.

use systemprompt_identifiers::DeviceId;
use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::grouped::{self, GroupedCard, GroupedRow};
use systemprompt_ui_components::indicators::StatusDot;
use systemprompt_ui_components::locale::{Elapsed, ago};
use systemprompt_ui_components::notice::{Callout, CalloutTone};
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::rune::{El, col, row};

use super::super::Ctx;
use super::frame::{button, not_ready, page, press, say, status, word};
use super::model::RemoteDesktopRow;
use super::words::PhoneRemoteWords as W;
use crate::state::remote::{PhoneRemoteHost, PhoneRemoteState};

fn seen(r: &PhoneRemoteState, d: &RemoteDesktopRow) -> String {
    if d.online {
        return word(r, W::Online).to_owned();
    }
    d.last_seen.map_or_else(
        || word(r, W::NotOnline).to_owned(),
        |at| {
            let seconds = u64::try_from((r.now - at).num_seconds()).unwrap_or(0);
            let when = ago(r.locale, Elapsed::from_seconds(seconds));
            say(r, W::LastSeen, &[("time", &when)])
        },
    )
}

fn desktop_row<S: PhoneRemoteHost>(c: &Ctx<'_>, r: &PhoneRemoteState, d: &RemoteDesktopRow) -> El {
    let presence = seen(r, d);
    let tone = if d.online {
        Tone::Success
    } else {
        Tone::Neutral
    };
    let id = d.id.clone();
    GroupedRow::new(format!("desktop-{}", d.id), d.name.clone())
        .subtitle(presence.clone())
        .meta(d.instance.clone())
        .leading(StatusDot::new(format!("desktop-dot-{}", d.id), tone, presence.clone()).build(c.t))
        .label(format!("{}, {presence}, {}", d.name, d.instance))
        .chevron()
        .on_press(press::<S>(move |r| r.open_desktop(id.clone())))
        .build(c.t)
}

fn rename<S: PhoneRemoteHost>(c: &Ctx<'_>, r: &PhoneRemoteState, id: &DeviceId) -> El {
    let sp = &c.t.layout.space;
    col()
        .key(format!("desktop-rename-{id}"))
        .w_full()
        .gap(sp.sm)
        .child(
            TextFieldProps::new(format!("desktop-name-{id}"), word(r, W::RenameLabel))
                .autofocus()
                .view(c.t, &r.rename, |s: &mut S| &mut s.remote().rename),
        )
        .child(
            row()
                .key("desktop-rename-actions")
                .w_full()
                .gap(sp.sm)
                .child(
                    button::<S>(
                        c,
                        (format!("desktop-rename-cancel-{id}"), word(r, W::Cancel)),
                        ButtonKind::Ghost,
                        PhoneRemoteState::cancel_rename,
                    )
                    .grow(1.0),
                )
                .child(
                    button::<S>(
                        c,
                        (format!("desktop-rename-save-{id}"), word(r, W::Save)),
                        ButtonKind::Primary,
                        PhoneRemoteState::save_rename,
                    )
                    .grow(1.0),
                ),
        )
}

fn unpair_confirm<S: PhoneRemoteHost>(
    c: &Ctx<'_>,
    r: &PhoneRemoteState,
    d: &RemoteDesktopRow,
) -> El {
    let sp = &c.t.layout.space;
    col()
        .key(format!("desktop-unpair-confirm-{}", d.id))
        .w_full()
        .gap(sp.sm)
        .role("alertdialog")
        .child(
            Callout::new(
                format!("desktop-unpair-callout-{}", d.id),
                CalloutTone::Warning,
                say(r, W::UnpairTitle, &[("name", &d.name)]),
                word(r, W::UnpairLead),
            )
            .size_class(c.size)
            .build(c.t),
        )
        .child(
            row()
                .key("desktop-unpair-actions")
                .w_full()
                .gap(sp.sm)
                .child(
                    button::<S>(
                        c,
                        (format!("desktop-keep-{}", d.id), word(r, W::Keep)),
                        ButtonKind::Secondary,
                        PhoneRemoteState::keep_paired,
                    )
                    .grow(1.0),
                )
                .child(
                    button::<S>(
                        c,
                        (format!("desktop-unpair-yes-{}", d.id), word(r, W::Unpair)),
                        ButtonKind::Danger,
                        PhoneRemoteState::unpair,
                    )
                    .grow(1.0),
                ),
        )
}

fn row_actions<S: PhoneRemoteHost>(c: &Ctx<'_>, r: &PhoneRemoteState, d: &RemoteDesktopRow) -> El {
    let rename_id = d.id.clone();
    let unpair_id = d.id.clone();
    row()
        .key(format!("desktop-actions-{}", d.id))
        .w_full()
        .gap(c.t.layout.space.sm)
        .child(button::<S>(
            c,
            (format!("desktop-rename-{}", d.id), word(r, W::Rename)),
            ButtonKind::Ghost,
            move |r| r.begin_rename(rename_id.clone()),
        ))
        .child(button::<S>(
            c,
            (format!("desktop-unpair-{}", d.id), word(r, W::Unpair)),
            ButtonKind::Ghost,
            move |r| r.ask_unpair(unpair_id.clone()),
        ))
}

fn desktop<S: PhoneRemoteHost>(c: &Ctx<'_>, r: &PhoneRemoteState, d: &RemoteDesktopRow) -> El {
    let card = GroupedCard::new(format!("desktop-card-{}", d.id), grouped::inset(c.t, None))
        .rows([desktop_row::<S>(c, r, d)])
        .build(c.t);
    let below = if r.renaming.as_ref() == Some(&d.id) {
        rename::<S>(c, r, &d.id)
    } else if r.unpairing.as_ref() == Some(&d.id) {
        unpair_confirm::<S>(c, r, d)
    } else {
        row_actions::<S>(c, r, d)
    };
    col()
        .key(format!("desktop-group-{}", d.id))
        .w_full()
        .gap(c.t.layout.space.xs)
        .child(card)
        .child(below)
}

pub(super) fn desktops<S: PhoneRemoteHost>(c: &Ctx<'_>, r: &PhoneRemoteState) -> El {
    let mut children = vec![button::<S>(
        c,
        ("remote-pair-desktop".to_owned(), word(r, W::PairTitle)),
        ButtonKind::Primary,
        PhoneRemoteState::start_pairing,
    )];
    if let Some(state) = not_ready::<S>(c, r, "desktops", &r.load) {
        children.push(state);
    } else if r.desktops.is_empty() {
        children.push(status(
            c,
            "desktops-empty",
            word(r, W::NoDesktops).to_owned(),
            false,
        ));
    } else {
        children.push(grouped::section_label(
            c.t,
            "desktops-heading",
            word(r, W::Desktops),
        ));
        children.extend(r.desktops.iter().map(|d| desktop::<S>(c, r, d)));
    }
    page::<S>(c, r, ("remote-desktops", false), children, None)
}
