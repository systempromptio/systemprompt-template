//! Section headers, dividers, cards, empty states, list rows and scroll areas.

use systemprompt_ui_components::button::ButtonProps;
use systemprompt_ui_components::card::Card;
use systemprompt_ui_components::empty_state::EmptyState;
use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::layout::{Divider, SectionHeader};
use systemprompt_ui_components::list_row::ListRow;
use systemprompt_ui_components::scroll::ScrollArea;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row, text};
use systemprompt_ui_components::theme::rune_kit::Button;

use crate::story::{Story, ignore, page};

fn rows(t: &Tokens, row: ListRow) -> El {
    page(
        t,
        col()
            .role("listbox")
            .label("Sessions")
            .child(row.on_press(ignore).build(t)),
    )
}

fn card(t: &Tokens, tone: Option<Tone>) -> El {
    let mut card = Card::new("usage")
        .title("Usage", None)
        .description("Tokens this week")
        .figure("1,024")
        .action(ButtonProps::new("open", "Open").view(t, ignore))
        .action(ButtonProps::new("share", "Share").view(t, ignore));
    if let Some(tone) = tone {
        card = card.tone(tone);
    }
    page(t, card.build(t))
}

pub(super) const STORIES: &[Story] = &[
    story!(
        "section-header/default",
        "Section header",
        "today",
        "A heading with a count and a trailing action, the only Tab stop.",
        |t, _| page(
            t,
            SectionHeader::new("today", "Today")
                .count(3)
                .trailing(Button::new("Clear").build(&t.kit).key("clear"))
                .build(t)
        )
    ),
    story!(
        "section-header/plain",
        "Section header, plain",
        "today",
        "A heading alone.",
        |t, _| page(t, SectionHeader::new("today", "Today").build(t))
    ),
    story!(
        "divider/horizontal",
        "Divider",
        "rule",
        "A horizontal rule, a separator to readers.",
        |t, _| page(t, Divider::horizontal().build(t).key("rule"))
    ),
    story!(
        "divider/labelled",
        "Divider, labelled",
        "older",
        "A rule with a label in it.",
        |t, _| page(
            t,
            Divider::horizontal().label("Older").build(t).key("older")
        )
    ),
    story!(
        "divider/vertical",
        "Divider, vertical",
        "bar",
        "A vertical rule between two items.",
        |t, _| page(
            t,
            row()
                .h(t.layout.row_tall)
                .gap(t.layout.space.sm)
                .child(text("Left"))
                .child(Divider::vertical().build(t).key("bar"))
                .child(text("Right"))
        )
    ),
    story!(
        "card/default",
        "Card",
        "usage",
        "A titled card with a figure and two actions in Tab order.",
        |t, _| card(t, None)
    ),
    story!(
        "card/toned",
        "Card, toned",
        "usage",
        "The same card in the accent tone.",
        |t, _| card(t, Some(Tone::Accent))
    ),
    story!(
        "empty-state/default",
        "Empty state",
        "empty",
        "An empty list: one muted line where the rows would start, no icon and no heading.",
        |t, _| page(t, EmptyState::new("empty", "No sessions yet").build(t))
    ),
    story!(
        "list-row/default",
        "List row",
        "plain",
        "A pressable row in a list: an option, enabled, not selected.",
        |t, _| rows(t, ListRow::new("plain", "Release notes"))
    ),
    story!(
        "list-row/focus",
        "List row, focus",
        "plain",
        "A row holding keyboard focus after one Tab.",
        1,
        |t, _| rows(t, ListRow::new("plain", "Release notes"))
    ),
    story!(
        "list-row/selected",
        "List row, selected",
        "chosen",
        "A selected row says selected.",
        |t, _| rows(t, ListRow::new("chosen", "Release notes").selected(true))
    ),
    story!(
        "list-row/disabled",
        "List row, disabled",
        "off",
        "A disabled row says so and takes no press.",
        |t, _| rows(t, ListRow::new("off", "Unavailable").disabled(true))
    ),
    story!(
        "list-row/subtitle",
        "List row, subtitle",
        "full",
        "A row with a subtitle under its title.",
        |t, _| rows(
            t,
            ListRow::new("full", "Release notes").subtitle("2 hours ago")
        )
    ),
    story!(
        "list-row/tall",
        "List row, tall",
        "full",
        "A tall row with leading and trailing parts.",
        |t, _| rows(
            t,
            ListRow::new("full", "Release notes")
                .subtitle("2 hours ago")
                .tall()
                .leading(text("RN").key("lead"))
                .trailing(text("12").key("trail"))
        )
    ),
    story!(
        "list-row/flush-middle",
        "List row, flush, middle elided",
        "host",
        "A flush row with no side insets whose address subtitle loses its middle, not its end.",
        |t, _| rows(
            t,
            ListRow::new("host", "Acme production")
                .subtitle("https://governance.eu-west-2.production.acme-corporation.example.com")
                .flush()
                .subtitle_middle()
        )
    ),
    story!(
        "scroll-area/default",
        "Scroll area",
        "rows",
        "A labelled scroll area over more rows than fit.",
        |t, _| page(
            t,
            col().h(t.layout.row_tall * 6.0).child(
                ScrollArea::new("rows")
                    .label("Sessions")
                    .children((0..40).map(|i| text(format!("Session {i}")).key(format!("row-{i}"))))
                    .build(t)
            )
        )
    ),
];
