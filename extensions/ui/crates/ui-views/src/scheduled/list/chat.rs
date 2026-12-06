//! The two ways to make a task, side by side over the list: Create with
//! chat (a chat opens with the setup prompt and the agent's proposal arrives
//! as a card to accept) and New task (the form).

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::El;

use crate::governance::touch_height;
use crate::scheduled::proposals::ProposalWords;
use crate::scheduled::strings::{ScheduledWords as W, word_at};
use crate::scheduled::{Dispatch, ScheduledIntent};

pub const SCHEDULED_NEW_CHAT_KEY: &str = "scheduled-new-chat";

// Why: both choices stand side by side, one press each, where DynWork hid
// them behind a menu: neither is a press further away than the other.
pub(crate) fn buttons<S: 'static>(
    t: &Tokens,
    (size, l): (SizeClass, Locale),
    send: Dispatch<S>,
) -> [El; 2] {
    let chat = ButtonProps::new(
        SCHEDULED_NEW_CHAT_KEY,
        ProposalWords::CreateWithChat.text(l),
    )
    .kind(ButtonKind::Secondary)
    .view(t, move |s: &mut S| send(s, ScheduledIntent::CreateWithChat))
    .min_h(touch_height(t, size));
    let new = ButtonProps::new("scheduled-new", word_at(l, size, W::NewTask))
        .kind(ButtonKind::Primary)
        .view(t, move |s: &mut S| send(s, ScheduledIntent::NewTask))
        .min_h(touch_height(t, size));
    [chat, new]
}
