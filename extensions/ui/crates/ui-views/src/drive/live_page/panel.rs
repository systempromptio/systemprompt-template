//! The permissions panel (dynapps `prompts.js`): each connector the page
//! declares with where the viewer stands on it and Forget, which is there
//! for every connector and inert where nothing is decided; and the status
//! line (`shell.js`): calls left, the heading being read, and what the
//! window withholds.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, el, row};
use systemprompt_ui_components::typography;

use super::panel_words::PanelWords as P;
use super::{LiveGrant, LiveIntent, LivePage};

#[must_use]
pub fn grant_key(index: usize) -> String {
    format!("live-grant-{index}")
}

#[must_use]
pub fn forget_key(index: usize) -> String {
    format!("live-forget-{index}")
}

pub(super) fn permissions<S: 'static>(
    t: &Tokens,
    page: &LivePage,
    (size, send): (SizeClass, fn(&mut S, LiveIntent)),
) -> El {
    let l = page.locale;
    let s = &t.layout.space;
    let mut list = col()
        .key("live-permissions")
        .role("list")
        .label(P::Title.text(l))
        .w_full()
        .gap(s.xxs);
    for (index, server) in page.servers.iter().enumerate() {
        let name = [("server", server.name.as_str())];
        let word = match server.grant {
            LiveGrant::Granted => P::Granted,
            LiveGrant::AskFirst => P::AskFirst,
            LiveGrant::Blocked => P::Blocked,
        };
        let said = word.say(l, &name);
        let forget = ButtonProps::new(forget_key(index), P::Forget.text(l))
            .kind(ButtonKind::Ghost)
            .size(ButtonSize::Small)
            .disabled(server.grant == LiveGrant::AskFirst)
            .view(t, move |state: &mut S| {
                send(state, LiveIntent::Revoke(index));
            })
            .label(P::ForgetLabel.say(l, &name));
        list = list.child(
            row()
                .key(grant_key(index))
                .role("listitem")
                .label(said.clone())
                .w_full()
                .gap(s.xs)
                .center_y()
                .child(
                    el().grow(1.0)
                        .min_w(s.none)
                        .child(typography::caption(t, size, said)),
                )
                .child(forget),
        );
    }
    col()
        .key("live-permissions-panel")
        .w_full()
        .gap(s.xxs)
        .child(typography::item_title(t, size, P::Title.text(l)))
        .child(list)
}

pub(super) fn status(t: &Tokens, page: &LivePage, size: SizeClass) -> El {
    let l = page.locale;
    let st = &page.status;
    let left = st.calls_left.to_string();
    let limit = st.limit.to_string();
    let mut line = row()
        .key("live-status")
        .role("status")
        .w_full()
        .gap(t.layout.space.sm)
        .child(
            typography::meta(
                t,
                size,
                P::CallsLeft.say(l, &[("left", left.as_str()), ("limit", limit.as_str())]),
            )
            .key("live-status-calls"),
        );
    if let Some(heading) = &st.reading {
        line = line.child(
            typography::meta(t, size, P::Reading.say(l, &[("heading", heading.as_str())]))
                .key("live-status-reading"),
        );
    }
    if st.withheld {
        line = line.child(
            typography::meta(t, size, P::Withheld.text(l))
                .key("live-status-withheld")
                .wrap(),
        );
    }
    line
}
