//! Why recall gives an open fact or holds it back, with the scores it weighed.

use systemprompt_ui_components::indicators::ProgressBar;
use systemprompt_ui_components::layout::SectionHeader;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::skeleton::Skeleton;
use systemprompt_ui_components::table::figure;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::typography;

use systemprompt_screens::brain::Load;

use super::model::WhyBody;
use super::strings::{self, BrainWords as W};

const WHY_LINES: usize = 2;

pub(super) fn why(
    t: &Tokens,
    why: &Load<WhyBody>,
    (size, locale): (SizeClass, Locale),
) -> Option<El> {
    let s = &t.layout.space;
    let body = match why {
        Load::Idle => return None,
        Load::Loading => Skeleton::new("why-lines", W::WhyLoading.text(locale))
            .lines(WHY_LINES)
            .build(t),
        Load::Failed(failure) => {
            typography::meta(t, size, strings::failure(locale, *failure)).wrap()
        },
        Load::Ready(why) => {
            let said = why.withheld.map_or_else(
                || W::WhyRecalled.text(locale).to_owned(),
                |reason| strings::why_withheld(locale, reason),
            );
            let names = strings::terms(locale);
            col()
                .key("why-body")
                .w_full()
                .gap(s.xs)
                .child(typography::body(t, size, said).key("why-said").wrap())
                .children(
                    names
                        .iter()
                        .zip(why.terms.iter())
                        .enumerate()
                        .map(|(i, (name, value))| meter(t, (i, name, *value), size)),
                )
        },
    };
    Some(
        col()
            .key("fact-why")
            .w_full()
            .gap(s.xxs)
            .child(SectionHeader::new("why-head", W::Why.text(locale)).build(t))
            .child(body),
    )
}

fn meter(t: &Tokens, (i, name, value): (usize, &str, f64), size: SizeClass) -> El {
    let fraction = value.clamp(0.0, 1.0) as f32;
    col()
        .key(format!("why-term-{i}"))
        .w_full()
        .gap(t.layout.space.xxs)
        .child(
            row()
                .w_full()
                .gap(t.layout.space.sm)
                .child(typography::meta(t, size, name).grow(1.0))
                .child(typography::meta(t, size, figure(value))),
        )
        .child(
            ProgressBar::new(format!("why-meter-{i}"))
                .fraction(fraction)
                .label(name)
                .build(t),
        )
}
