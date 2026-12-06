//! A live page drawn: who published it and what it may call, the prompt it
//! waits on above its frame, and the frame itself as an empty slot the host
//! fills with its web pane, inert while a prompt shows.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::empty_state::EmptyState;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::notice::{Callout, CalloutTone};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, el, row};
use systemprompt_ui_components::typography;

use super::panel::{permissions, status};
use super::words::LiveWords as W;
use super::{LiveFrame, LiveIntent, LivePage, LivePrompt, LiveReport};

type Calls<S> = (SizeClass, fn(&mut S, LiveIntent), fn(&mut S, LiveReport));

#[must_use]
pub fn live_frame_key(pane: u32) -> String {
    format!("live-frame-{pane}")
}

fn press<S: 'static>(
    t: &Tokens,
    (key, label, kind): (&str, &str, ButtonKind),
    (send, intent): (fn(&mut S, LiveIntent), LiveIntent),
) -> El {
    ButtonProps::new(key.to_owned(), label.to_owned())
        .kind(kind)
        .size(ButtonSize::Small)
        .view(t, move |s: &mut S| send(s, intent))
}

fn refresh<S: 'static>(t: &Tokens, page: &LivePage, send: fn(&mut S, LiveIntent)) -> Option<El> {
    matches!(page.frame, LiveFrame::Shown { .. }).then(|| {
        press(
            t,
            (
                "live-refresh",
                W::Refresh.text(page.locale),
                ButtonKind::Ghost,
            ),
            (send, LiveIntent::Refresh),
        )
    })
}

fn policy(t: &Tokens, page: &LivePage, size: SizeClass) -> El {
    let l = page.locale;
    let s = &t.layout.space;
    let mut calls = col()
        .key("live-calls")
        .role("list")
        .label(W::Calls.text(l))
        .w_full()
        .gap(s.xxs);
    let mut any = false;
    for server in &page.servers {
        for tool in &server.tools {
            any = true;
            let word = if tool.writes { W::Writes } else { W::Reads };
            let said = word.say(
                l,
                &[
                    ("tool", tool.name.as_str()),
                    ("server", server.name.as_str()),
                ],
            );
            let key = format!("live-call-{}-{}", server.id.as_str(), tool.name.as_str());
            calls = calls.child(
                typography::caption(t, size, said.clone())
                    .key(key)
                    .role("listitem")
                    .label(said),
            );
        }
    }
    if !any {
        calls = calls.child(typography::caption(t, size, W::NoCalls.text(l)).key("live-no-calls"));
    }
    col()
        .key("live-policy")
        .w_full()
        .gap(s.xxs)
        .child(
            typography::meta(
                t,
                size,
                W::Publisher.say(l, &[("name", page.publisher.as_str())]),
            )
            .key("live-publisher"),
        )
        .child(typography::item_title(t, size, W::Calls.text(l)))
        .child(calls)
}

fn prompt<S: 'static>(
    t: &Tokens,
    page: &LivePage,
    asked: &LivePrompt,
    (size, send): (SizeClass, fn(&mut S, LiveIntent)),
) -> El {
    let l = page.locale;
    let s = &t.layout.space;
    let (title, mut lines) = match asked {
        LivePrompt::Consent { servers } => {
            let mut lines = vec![W::ConsentText.text(l).to_owned()];
            lines.extend(servers.iter().map(|id| page.server_name(id)));
            lines.push(W::ConsentLater.text(l).to_owned());
            (W::ConsentTitle, lines)
        },
        LivePrompt::Confirm {
            server,
            tool,
            connector,
            ..
        } => {
            let server = page.server_name(server);
            let args = [("tool", tool.as_str()), ("server", server.as_str())];
            let mut lines = vec![W::ConfirmText.say(l, &args)];
            if *connector {
                lines.push(W::ConfirmConnector.say(l, &args));
            }
            (W::ConfirmTitle, lines)
        },
    };
    if let LivePrompt::Confirm { summary, .. } = asked {
        lines.extend(summary.iter().map(|(k, v)| format!("{k}: {v}")));
    }
    let body = lines.into_iter().enumerate().fold(
        col().key("live-prompt-lines").w_full().gap(s.xxs),
        |c, (i, line)| {
            c.child(
                typography::body(t, size, line)
                    .key(format!("live-prompt-line-{i}"))
                    .wrap(),
            )
        },
    );
    let actions = row()
        .key("live-prompt-actions")
        .w_full()
        .gap(s.xs)
        .justify_end()
        .child(press(
            t,
            ("live-deny", W::Deny.text(l), ButtonKind::Ghost),
            (send, LiveIntent::Deny),
        ))
        .child(press(
            t,
            (
                "live-allow-always",
                W::AllowAlways.text(l),
                ButtonKind::Secondary,
            ),
            (send, LiveIntent::AllowAlways),
        ))
        .child(press(
            t,
            ("live-allow-once", W::AllowOnce.text(l), ButtonKind::Primary),
            (send, LiveIntent::AllowOnce),
        ));
    col()
        .key("live-prompt")
        .role("alertdialog")
        .label(title.text(l))
        .w_full()
        .gap(s.xs)
        .child(typography::item_title(t, size, title.text(l)))
        .child(body)
        .child(actions)
}

fn frame<S: 'static>(t: &Tokens, page: &LivePage, (size, send, report): Calls<S>) -> El {
    let l: Locale = page.locale;
    match &page.frame {
        LiveFrame::Pending => EmptyState::new("live-pending", W::Pending.text(l)).build(t),
        LiveFrame::Shown { pane } => el()
            .key(live_frame_key(*pane))
            .role("document")
            .label(W::Frame.say(l, &[("name", page.name.as_str())]))
            .disabled(page.prompt.is_some())
            .w_full()
            .grow(1.0)
            .min_h(t.layout.space.none)
            .on_layout(move |s: &mut S, r: [f32; 4]| {
                report(
                    s,
                    LiveReport::Place {
                        x: r[0].round() as i32,
                        y: r[1].round() as i32,
                        width: r[2].round() as i32,
                        height: r[3].round() as i32,
                    },
                );
            }),
        LiveFrame::Refused { reason } => Callout::new(
            "live-refused",
            CalloutTone::Danger,
            W::RefusedTitle.text(l),
            reason.clone(),
        )
        .next_step(W::RefusedNext.text(l))
        .size_class(size)
        .build(t),
        LiveFrame::Unavailable => Callout::new(
            "live-unavailable",
            CalloutTone::Warning,
            W::UnavailableTitle.text(l),
            W::Unavailable.text(l),
        )
        .size_class(size)
        .action(W::Retry.text(l), move |s: &mut S| {
            send(s, LiveIntent::Retry);
        })
        .build(t),
    }
}

#[must_use]
pub fn live_page<S: 'static>(t: &Tokens, page: &LivePage, (size, send, report): Calls<S>) -> El {
    let l = page.locale;
    let mut root = col()
        .key("live-page")
        .role("group")
        .label(W::Page.text(l))
        .w_full()
        .h_full()
        .gap(t.layout.space.sm)
        .child(policy(t, page, size))
        .child(permissions(t, page, (size, send)));
    if let Some(button) = refresh(t, page, send) {
        root = root.child(button);
    }
    if let Some(asked) = &page.prompt {
        root = root.child(prompt(t, page, asked, (size, send)));
    }
    root.child(frame(t, page, (size, send, report)))
        .child(status(t, page, size))
}
