//! A run's outputs: each tool result in the order it arrived, the tool and
//! when over what it returned in mono, wrapped and never cut.

use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col};
use systemprompt_ui_components::typography;

use super::page::{PageBody, PageWords, page};
use super::{OutputsModel, strings};
use crate::governance::ago_words;
use crate::look;

const WORDS: PageWords<'static> = PageWords {
    key: "outputs",
    title: strings::OUTPUTS,
    failed: strings::OUTPUTS_FAILED,
    empty: strings::OUTPUTS_EMPTY,
};

pub fn outputs<S: 'static>(
    t: &Tokens,
    model: &OutputsModel,
    size: SizeClass,
    retry: fn(&mut S),
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let rows = model
        .outputs
        .iter()
        .map(|item| {
            col()
                .key(format!("output-{}", item.key))
                .role("group")
                .label(strings::output_label(&item.tool, item.ago))
                .w_full()
                .gap(s.xxs)
                .child(
                    typography::meta(t, size, format!("{}, {}", item.tool, ago_words(item.ago)))
                        .key("output-head")
                        .truncate()
                        .a11y_hidden(),
                )
                .child(
                    typography::mono(t, size, item.body.clone())
                        .key("output-body")
                        .wrap()
                        .w_full()
                        .px(s.sm)
                        .py(s.xs)
                        .radius(k.radius.sm)
                        .fill(look::quiet_fill(t)),
                )
        })
        .collect();
    let held = PageBody {
        trailing: None,
        retry,
        rows,
    };
    page(t, &WORDS, &model.load, size, held)
}
