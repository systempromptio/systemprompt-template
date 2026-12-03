//! What the business pages share: the read's state drawn in place of
//! the content, a small action button, a pressable row and a section.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::layout::SectionHeader;
use systemprompt_ui_components::list_row::ListRow;
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col};

use super::strings::{BizWords as W, say, word};
use crate::governance::{Failure, PageLoad, failed_in, muted_line};

// Why: loading, a failed read and an empty page stand where the content
// would; a ready or stale page draws its content, so this is `None`.
pub(super) fn load_state<S: 'static>(
    t: &Tokens,
    (key, what): (&str, &str),
    load: &PageLoad,
    (size, locale): (SizeClass, Locale),
    retry: impl Fn(&mut S) + 'static,
) -> Option<El> {
    match load {
        PageLoad::Loading => Some(muted_line(
            t,
            &format!("{key}-loading"),
            word(locale, W::Loading),
            size,
        )),
        PageLoad::Failed { cause } => {
            let title = say(locale, W::ReadFailed, &[("what", what)]);
            let again = ButtonProps::new(format!("{key}-retry"), word(locale, W::Retry))
                .kind(ButtonKind::Secondary)
                .view(t, retry);
            let failed_key = format!("{key}-failed");
            let failure = Failure {
                key: &failed_key,
                title: &title,
                cause,
            };
            Some(failed_in(t, &failure, size, again, locale))
        },
        PageLoad::Ready
        | PageLoad::Empty
        | PageLoad::Offline
        | PageLoad::Refused(_)
        | PageLoad::Stale { .. } => None,
    }
}

pub(super) fn action<S: 'static, I: Clone + 'static>(
    t: &Tokens,
    (key, label): (&str, &str),
    (kind, busy): (ButtonKind, bool),
    send: fn(&mut S, I),
    intent: I,
) -> El {
    ButtonProps::new(key.to_owned(), label)
        .kind(kind)
        .size(ButtonSize::Small)
        .disabled(busy)
        .view(t, move |s: &mut S| send(s, intent.clone()))
}

pub(super) fn pressable<S: 'static, I: Clone + 'static>(
    row: ListRow,
    size: SizeClass,
    send: fn(&mut S, I),
    intent: I,
) -> ListRow {
    row.size_class(size)
        .on_press(move |s: &mut S| send(s, intent.clone()))
}

// Why: a titled block of rows, or its one muted line when it has none.
pub(super) fn section(
    t: &Tokens,
    (key, title): (&str, &str),
    rows: Vec<El>,
    (size, empty): (SizeClass, &str),
) -> El {
    let body = if rows.is_empty() {
        vec![muted_line(t, &format!("{key}-empty"), empty, size)]
    } else {
        rows
    };
    col()
        .key(key.to_owned())
        .w_full()
        .gap(t.layout.space.xxs)
        .child(SectionHeader::new(format!("{key}-title"), title).build(t))
        .children(body)
}
