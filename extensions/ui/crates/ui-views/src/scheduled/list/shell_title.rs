//! The Scheduled page title drawn through the shared view shell.

use systemprompt_ui_components::drawer::ViewShell;
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::El;

use crate::scheduled::strings::{ScheduledWords as W, word};

pub(crate) fn title<S: 'static>(t: &Tokens, (size, l): (SizeClass, Locale)) -> El {
    ViewShell::<S> {
        key: "scheduled".to_owned(),
        title: word(l, W::Title).to_owned(),
        size,
        locale: l,
        window: (t.layout.space.none, t.layout.space.none),
        reduced: true,
        nav: None,
        details: None,
    }
    .build(t, &mut Vec::new())
}
