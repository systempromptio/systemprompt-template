//! The `DynWork` port's time and pairing pieces: the date-time input and
//! the pairing QR code, each in its states.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::date_time::{DateSegment, DateTimeInput, DateTimeState, parse};
use systemprompt_ui_components::qr::QrView;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, text};

use crate::story::{Gallery, Story, page};

const ZONES: [&str; 3] = ["UTC", "Europe/Brussels", "America/New_York"];

fn when(
    t: &Tokens,
    wall: &str,
    zone: &str,
    typed: Option<(DateSegment, &str)>,
    disabled: bool,
) -> El {
    let Some(parsed) = parse(wall) else {
        return page(t, text(format!("{wall} is not a date-time")));
    };
    let mut state = DateTimeState::new(parsed, zone);
    state.typed = typed.map(|(segment, digits)| (segment, digits.to_owned()));
    let input = DateTimeInput::new(
        "when",
        "Runs at",
        |g: &mut Gallery| &mut g.port.when,
        |g: &mut Gallery| &mut g.port.zone,
        |_, _| {},
    )
    .zones(&ZONES)
    .disabled(disabled);
    page(t, input.build(t, &state))
}

fn pairing(t: &Tokens, payload: &str, copy: bool) -> El {
    let mut code = QrView::new("pair", payload).label("Pairing code");
    if copy {
        code = code.action(
            ButtonProps::new("pair-copy", "Copy code")
                .kind(ButtonKind::Secondary)
                .view(t, crate::story::ignore),
        );
    }
    page(t, code.build(t))
}

pub(super) const STORIES: &[Story] = &[
    story!(
        "date-time/value",
        "Date-time input",
        "when",
        "Year, month, day, hour and minute, the zone under them, the value said in words.",
        |t, _| when(t, "2026-12-02 09:30", "Europe/Brussels", None, false)
    ),
    story!(
        "date-time/typing",
        "Date-time input, typing",
        "when",
        "One digit typed into the minute: it waits for the second.",
        |t, _| when(
            t,
            "2026-12-02 09:30",
            "UTC",
            Some((DateSegment::Minute, "4")),
            false
        )
    ),
    story!(
        "date-time/skipped",
        "Date-time input, DST gap",
        "when",
        "A time the spring change skips is invalid and says what it becomes.",
        |t, _| when(t, "2026-03-29 02:30", "Europe/Brussels", None, false)
    ),
    story!(
        "date-time/unknown-zone",
        "Date-time input, unknown zone",
        "when",
        "A stored zone the zone database lacks is kept and announced.",
        |t, _| when(t, "2026-12-02 09:30", "Mars/Olympus", None, false)
    ),
    story!(
        "date-time/disabled",
        "Date-time input, disabled",
        "when",
        "A disabled input shows its value and takes no keys.",
        |t, _| when(t, "2026-12-02 09:30", "UTC", None, true)
    ),
    story!(
        "qr/pairing",
        "Pairing QR code",
        "pair",
        "The pairing link as dark modules on a light square with its quiet zone.",
        |t, _| pairing(t, "sp-pair://demo.systemprompt.io/pair/7f3a9c", false)
    ),
    story!(
        "qr/copy",
        "Pairing QR code, copy",
        "pair",
        "The code with the caller's copy action under it.",
        |t, _| pairing(t, "sp-pair://demo.systemprompt.io/pair/7f3a9c", true)
    ),
    story!(
        "qr/too-long",
        "Pairing QR code, too long",
        "pair",
        "A payload past the largest code says so instead of drawing.",
        |t, _| pairing(t, &"x".repeat(8000), false)
    ),
];
