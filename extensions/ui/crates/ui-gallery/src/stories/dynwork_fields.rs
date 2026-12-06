//! The `DynWork` port's field pieces: the mention field, the multiselect, the
//! row editor and the zone picker, each in its states.

use systemprompt_ui_components::mention_field::{MentionField, MentionState, Person};
use systemprompt_ui_components::multiselect::{MultiChoice, MultiSelect, Pick};
use systemprompt_ui_components::row_editor::{
    EditorRow, EditorRowKind, RowEditor, RowEvents, repeated_flags,
};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, TextEdit};
use systemprompt_ui_components::zone_picker::{ZonePicker, ZoneState};

use crate::story::{Gallery, Story, page};

fn people() -> Vec<Person> {
    ["Ada Lovelace", "Alan Turing", "Grace Hopper"]
        .iter()
        .enumerate()
        .map(|(i, name)| Person {
            id: format!("p{i}"),
            name: (*name).to_owned(),
        })
        .collect()
}

fn mention(t: &Tokens, typed: &str, field: &MentionField) -> El {
    let state = MentionState {
        edit: TextEdit::new(typed),
        ..MentionState::default()
    };
    page(t, field.view::<Gallery>(t, &state, |g| &mut g.port.mention))
}

fn ask() -> MentionField {
    MentionField::new("mention", "Message")
        .people(people())
        .agent(true)
        .placeholder("Write a message")
}

fn channels() -> MultiSelect {
    let choice = |value: &str, label: &str| MultiChoice {
        value: value.to_owned(),
        label: label.to_owned(),
    };
    MultiSelect::new(
        "channels",
        "Channels",
        vec![
            choice("mail", "Email"),
            choice("chat", "Chat"),
            choice("sms", "Text message"),
        ],
    )
    .all_default(true)
}

fn multi(t: &Tokens, field: &MultiSelect, value: &Pick) -> El {
    page(t, field.view::<Gallery>(t, value, |_, _| {}))
}

fn rows(
    t: &Tokens,
    g: &Gallery,
    count: usize,
    edit: impl Fn(RowEditor<'_, Gallery>) -> RowEditor<'_, Gallery>,
) -> El {
    let names: Vec<&str> = g.port.names[..count]
        .iter()
        .map(|e| e.text.as_str())
        .collect();
    let flags = repeated_flags(&names);
    let list = (0..count)
        .map(|i| EditorRow {
            name: &g.port.names[i],
            value: Some(&g.port.values[i]),
            repeated: flags[i],
        })
        .collect();
    let events = RowEvents {
        name: |g: &mut Gallery, i| &mut g.port.names[i],
        value: Some(|g: &mut Gallery, i| &mut g.port.values[i]),
        add: crate::story::ignore,
        remove: |_, _| {},
    };
    let editor =
        RowEditor::new("variables", "Variables", EditorRowKind::Variables, events).rows(list);
    page(t, edit(editor).build(t))
}

const ZONES: [&str; 5] = [
    "UTC",
    "Europe/Brussels",
    "Europe/London",
    "America/New_York",
    "Asia/Tokyo",
];

fn zones(t: &Tokens, search: &str, stored: &str, disabled: bool) -> El {
    let state = ZoneState {
        search: TextEdit::new(search),
        active: 0,
    };
    let picker = ZonePicker::new(
        "zone",
        "Time zone",
        |g: &mut Gallery| &mut g.port.zone,
        |_, _| {},
    )
    .zones(&ZONES, stored)
    .disabled(disabled);
    page(t, picker.build(t, &state))
}

pub(super) const STORIES: &[Story] = &[
    story!(
        "mention-field/empty",
        "Mention field",
        "mention",
        "An empty mention field shows its placeholder and no list.",
        |t, _| mention(t, "", &ask())
    ),
    story!(
        "mention-field/open",
        "Mention field, open",
        "mention",
        "An @ after a space lists the agent first, then the people whose names hold the word.",
        |t, _| mention(t, "Ask @a", &ask())
    ),
    story!(
        "mention-field/invalid",
        "Mention field, invalid",
        "mention",
        "A refused message marks the field invalid and says why.",
        |t, _| mention(
            t,
            "",
            &ask().error(Some("Write a message first".to_owned()))
        )
    ),
    story!(
        "mention-field/disabled",
        "Mention field, disabled",
        "mention",
        "A disabled field keeps its text and opens no list.",
        |t, _| mention(t, "Ask @a", &ask().disabled(true))
    ),
    story!(
        "mention-field/read-only",
        "Mention field, read-only",
        "mention-note",
        "A read-only conversation shows its note in the field's place.",
        |t, _| mention(t, "", &ask().read_only(true))
    ),
    story!(
        "multiselect/all",
        "Multiselect, all",
        "channels",
        "The all default: every switch on, with the note that later choices are picked too.",
        |t, _| multi(t, &channels(), &Pick::All)
    ),
    story!(
        "multiselect/some",
        "Multiselect, some",
        "channels",
        "One choice unpicked from all: the rest stay on.",
        |t, _| multi(
            t,
            &channels(),
            &Pick::Some(vec!["mail".to_owned(), "sms".to_owned()])
        )
    ),
    story!(
        "multiselect/invalid",
        "Multiselect, invalid",
        "channels",
        "Nothing picked where one is needed: the error is announced.",
        |t, _| multi(
            t,
            &channels()
                .all_default(false)
                .error(Some("Pick at least one channel".to_owned())),
            &Pick::Some(Vec::new())
        )
    ),
    story!(
        "multiselect/disabled",
        "Multiselect, disabled",
        "channels",
        "A disabled group keeps its picks and takes no focus.",
        |t, _| multi(t, &channels().disabled(true), &Pick::All)
    ),
    story!(
        "multiselect/empty",
        "Multiselect, empty",
        "channels",
        "A group with no choices says so.",
        |t, _| multi(
            t,
            &MultiSelect::new("channels", "Channels", Vec::new()),
            &Pick::All
        )
    ),
    story!(
        "row-editor/rows",
        "Row editor",
        "variables",
        "Two variables, each a name and a value with a remove button, then Add.",
        |t, g| rows(t, g, 2, |e| e)
    ),
    story!(
        "row-editor/repeated",
        "Row editor, repeated",
        "variables",
        "A name used twice marks both of its rows invalid.",
        |t, g| rows(t, g, 3, |e| e)
    ),
    story!(
        "row-editor/full",
        "Row editor, full",
        "variables",
        "At the maximum Add is off and a line says why.",
        |t, g| rows(t, g, 2, |e| e.max(2))
    ),
    story!(
        "row-editor/empty",
        "Row editor, empty",
        "variables",
        "No rows yet: only Add.",
        |t, g| rows(t, g, 0, |e| e)
    ),
    story!(
        "row-editor/disabled",
        "Row editor, disabled",
        "variables",
        "A disabled editor keeps its rows and takes no input.",
        |t, g| rows(t, g, 2, |e| e.disabled(true))
    ),
    compact_story!(
        "row-editor/compact",
        "Row editor, compact",
        "variables",
        "At Compact each row's fields stack.",
        |t, g| rows(t, g, 2, |e| e.size_class(SizeClass::Compact))
    ),
    story!(
        "zone-picker/list",
        "Zone picker",
        "zone",
        "The zones listed under the search field, the stored one chosen.",
        |t, _| zones(t, "", "Europe/Brussels", false)
    ),
    story!(
        "zone-picker/search",
        "Zone picker, search",
        "zone",
        "Typing narrows the list; every word must match.",
        |t, _| zones(t, "europe lon", "Europe/Brussels", false)
    ),
    story!(
        "zone-picker/no-match",
        "Zone picker, no match",
        "zone",
        "A search that matches nothing says so.",
        |t, _| zones(t, "atlantis", "UTC", false)
    ),
    story!(
        "zone-picker/unlisted",
        "Zone picker, unlisted",
        "zone",
        "A stored zone missing from the list is kept, marked and selectable.",
        |t, _| zones(t, "", "Asia/Kathmandu", false)
    ),
    story!(
        "zone-picker/disabled",
        "Zone picker, disabled",
        "zone",
        "A disabled picker shows its zones and takes no input.",
        |t, _| zones(t, "", "UTC", true)
    ),
];
