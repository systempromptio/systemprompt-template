//! What every tab draws around a read: its opening line, and its loading,
//! refused and failed states through the page scaffold's helpers.

use systemprompt_screens::brain::{BrainFailure, Load};
use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::page::{failed as page_failed, loading as page_loading, refused};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::skeleton::RowKind;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::El;
use systemprompt_ui_components::typography;

use super::page::act;
use super::strings::{BrainWords as W, MoreWords as M};
use super::{BrainIntent, Dispatch, strings};

pub(super) fn intro(t: &Tokens, key: &str, line: &str, size: SizeClass) -> El {
    typography::body(t, size, line).key(key.to_owned()).wrap()
}

pub(super) fn read_state<T, S: 'static>(
    t: &Tokens,
    key: &str,
    load: &Load<T>,
    (size, locale): (SizeClass, Locale),
    (rows, send): (usize, Dispatch<S>),
) -> Option<El> {
    match load {
        Load::Idle | Load::Loading => Some(page_loading(
            t,
            &format!("{key}-loading"),
            (RowKind::Subtitled, rows),
            locale,
        )),
        Load::Failed(BrainFailure::Forbidden) => Some(refused(
            t,
            (&format!("{key}-refused"), M::ReadRefused.text(locale)),
            size,
            None,
            locale,
        )),
        Load::Failed(failure) => {
            let retry = act(
                t,
                (&format!("{key}-retry"), W::Retry.text(locale)),
                ButtonKind::Secondary,
                size,
                (send, BrainIntent::RetryLoad),
            );
            Some(page_failed(
                t,
                (
                    &format!("{key}-failed"),
                    W::Unavailable.text(locale),
                    strings::failure(locale, *failure),
                ),
                size,
                retry,
                locale,
            ))
        },
        Load::Ready(_) => None,
    }
}
