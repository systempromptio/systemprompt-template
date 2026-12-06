//! The inbox page's parts: the shared builder context, its buttons, the unread
//! count, the day groups of rows and the filter bar.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::chip::{Chip, ChipSize};
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::tabs::segmented::SegmentedProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col, row};

use super::group_row::group_row;
use super::row::{day_heading, divided, notice_row};
use super::strings::{self, NoticeWords as W, word};
use super::{
    Dispatch, FeedLoad, InboxEntry, InboxFilter, InboxModel, NoticeDay, NotificationIntent,
};
use crate::governance::touch_height;

// Why: what every inbox builder shares: the tokens, the size class and
// where intents go.
pub(super) struct InboxCtx<'a, S> {
    pub(super) t: &'a Tokens,
    pub(super) size: SizeClass,
    pub(super) send: Dispatch<S>,
}

impl<S> Clone for InboxCtx<'_, S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S> Copy for InboxCtx<'_, S> {}

// Why: a page action or a row's follow-up keeps its own width; only its
// height grows to the touch target on a phone.
pub(super) fn button<S: 'static>(
    c: InboxCtx<'_, S>,
    key: &str,
    words: &str,
    kind: ButtonKind,
    intent: NotificationIntent,
) -> El {
    let (t, size, send) = (c.t, c.size, c.send);
    ButtonProps::new(key.to_owned(), words.to_owned())
        .kind(kind)
        .size(ButtonSize::Small)
        .view(t, move |state: &mut S| send(state, intent.clone()))
        .min_h(touch_height(t, size))
}

// Why: Mark all read speaks for a list that has arrived; while it loads,
// fails or is refused it would act on a guess.
pub(super) const fn known(load: &FeedLoad) -> bool {
    matches!(
        load,
        FeedLoad::Ready | FeedLoad::Empty | FeedLoad::Stale { .. }
    )
}

// Why: the unread count is the page's label for assistive tech, not a
// figure drawn in the chrome.
pub(super) fn count(model: &InboxModel) -> Option<El> {
    known(&model.load).then(|| {
        col()
            .key("inbox-count")
            .role("status")
            .label(strings::unread(model.locale, model.unread, model.capped))
            .live_region(LiveRegion::Polite)
    })
}

pub(super) fn groups<S: 'static>(
    t: &Tokens,
    model: &InboxModel,
    size: SizeClass,
    send: Dispatch<S>,
) -> Vec<El> {
    let l = model.locale;
    let mut out: Vec<(NoticeDay, Vec<El>)> = Vec::new();
    for entry in model.entries() {
        let at = entry.day();
        let el = match &entry {
            InboxEntry::One(notice) => {
                notice_row(t, notice, model.mark(&notice.id), (size, l), send)
            },
            InboxEntry::Group(group) => group_row(t, group, model, size, send),
        };
        match out.last_mut() {
            Some((day, rows)) if *day == at => rows.push(el),
            _ => out.push((at, vec![el])),
        }
    }
    out.into_iter()
        .map(|(day, rows)| {
            // Why: the group's key names its day in English whatever the
            // language, so the host and the tests find it by one name.
            let named = strings::day(day);
            let (id, words) = (word(Locale::En, named), word(l, named));
            let group = format!("inbox-day-{id}");
            col()
                .key(group.clone())
                .role("list")
                .label(words)
                .w_full()
                .child(day_heading(t, size, format!("{group}-title"), words))
                .children(divided(t, &group, rows))
        })
        .collect()
}

// Why: All or Unread, the sources this feed holds (none picked is every
// source) and Hide read, which stands in for a clear the instance does not
// offer yet.
pub(super) fn filters<S: 'static>(c: InboxCtx<'_, S>, model: &InboxModel) -> El {
    let (t, size, send, l) = (c.t, c.size, c.send, model.locale);
    let options = vec![
        word(l, W::FilterAll).to_owned(),
        word(l, W::FilterUnread).to_owned(),
    ];
    let picked = match model.filter {
        InboxFilter::All => 0,
        InboxFilter::Unread => 1,
    };
    let mut segmented = SegmentedProps::new("inbox-filter", word(l, W::FilterLabel), options)
        .selected(Some(picked))
        .compact();
    if size == SizeClass::Compact {
        segmented = segmented.touch();
    }
    let segmented = segmented.view(t, move |state: &mut S, at: usize| {
        let filter = if at == 1 {
            InboxFilter::Unread
        } else {
            InboxFilter::All
        };
        send(state, NotificationIntent::Filter(filter));
    });
    let sources = model.sources().into_iter().map(|source| {
        let name = word(l, strings::source(source));
        Chip::new(format!("inbox-source-{name}"), name)
            .size(ChipSize::Md)
            .selected(model.picked.contains(&source))
            .size_class(size)
            .on_press(move |state: &mut S| {
                send(state, NotificationIntent::ToggleSource(source));
            })
            .build(t)
    });
    let hide = Chip::new("inbox-hide-read", word(l, W::HideRead))
        .size(ChipSize::Md)
        .selected(model.hide_read)
        .size_class(size)
        .on_press(move |state: &mut S| send(state, NotificationIntent::ToggleHideRead))
        .build(t);
    row()
        .key("inbox-filters")
        .role("toolbar")
        .label(word(l, W::Sources))
        .w_full()
        .flex_wrap()
        .gap(t.layout.space.sm)
        .center_y()
        .pl(t.layout.space.sm)
        .child(segmented)
        .children(sources)
        .child(hide)
}
