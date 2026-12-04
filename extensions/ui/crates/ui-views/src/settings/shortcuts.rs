//! The keyboard shortcuts sheet: every group's binding table as one
//! searchable list, only the intents that have a key, each binding drawn
//! as a quiet line in the platform's notation, the rows on
//! the section heading's leading edge, each group a flat section. An intent
//! reached only from the command palette is listed there, not here. The frame's
//! table names its commands; the other tables name an intent by its palette
//! title in the reader's language or, failing that, by its variant in words. A
//! phone has no keyboard to learn, so the section is not offered at Compact.

use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::shortcut::{Platform, format};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::typography;

use super::layout::row_height;
use super::strings::Words;
use super::{SettingsHost, SettingsModel};
use crate::approvals::approvals_bindings_in;
use crate::artifact::artifact_bindings;
use crate::brain::brain_bindings_in;
use crate::composer::composer_bindings_in;
use crate::drive::drive_bindings_in;
use crate::frame::{destination_keys, frame_commands};
use crate::governance::{governance_bindings_in, muted_line};
use crate::notifications::notification_bindings_in;
use crate::signin::signin_bindings_in;
use crate::transcript::{Binding, Reach, RowRef, transcript_bindings_in};

/// One action and the binding that reaches it, in the neutral notation
/// ("Mod+Shift+P"), if any.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShortcutRow {
    pub action: String,
    pub keys: Option<String>,
}

/// A titled group of shortcuts, as the sheet lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShortcutGroup {
    pub title: &'static str,
    pub rows: Vec<ShortcutRow>,
}

// Why: a table written before the neutral notation names the command key
// "Cmd"; on Linux and Windows that key is Ctrl, which is what "Mod" says.
fn neutral(spec: &str) -> String {
    spec.split('+')
        .map(|k| {
            if k.eq_ignore_ascii_case("cmd") {
                "Mod"
            } else {
                k
            }
        })
        .collect::<Vec<_>>()
        .join("+")
}

// Why: `ToggleRow(RowRef(""))` reads as "Toggle row": the variant's name,
// split at its capitals.
fn variant_words<I: std::fmt::Debug>(intent: &I) -> String {
    let debug = format!("{intent:?}");
    let name: String = debug
        .chars()
        .take_while(char::is_ascii_alphanumeric)
        .collect();
    let mut out = String::new();
    for (i, c) in name.chars().enumerate() {
        if c.is_ascii_uppercase() && i > 0 {
            out.push(' ');
            out.push(c.to_ascii_lowercase());
        } else {
            out.push(c);
        }
    }
    out
}

fn from_table<I: Clone + std::fmt::Debug>(
    title: &'static str,
    table: &[Binding<I>],
) -> ShortcutGroup {
    let probe = || Some(RowRef(String::new()));
    let mut rows: Vec<(String, ShortcutRow)> = Vec::new();
    for binding in table {
        let Some(intent) = binding.intent(probe()) else {
            continue;
        };
        let id = variant_words(&intent);
        let at = rows
            .iter()
            .position(|(known, _)| *known == id)
            .unwrap_or_else(|| {
                rows.push((
                    id.clone(),
                    ShortcutRow {
                        action: id,
                        keys: None,
                    },
                ));
                rows.len() - 1
            });
        let Some((_, entry)) = rows.get_mut(at) else {
            continue;
        };
        match binding.reach {
            Reach::Chord(keys) => entry.keys = Some(neutral(keys)),
            Reach::Palette(words) => words.clone_into(&mut entry.action),
        }
    }
    ShortcutGroup {
        title,
        rows: rows.into_iter().map(|(_, row)| row).collect(),
    }
}

// Why: the groups with their titles and palette names in `l`. Drive's and
// the artifact's tables have no language of their own yet, and the
// composer's, sign-in's and approvals' English tables are still read here
// until their tests take the language and the English forms go.
#[must_use]
pub fn shortcut_groups_in(l: Locale) -> Vec<ShortcutGroup> {
    let w = |key: Words| key.text(l);
    let frame = ShortcutGroup {
        title: w(Words::GroupWindow),
        rows: frame_commands()
            .iter()
            .map(|c| ShortcutRow {
                action: c.label_in(l).to_owned(),
                keys: c.keybind.map(str::to_owned),
            })
            .chain(destination_keys().iter().map(|d| ShortcutRow {
                action: d.label_in(l).to_owned(),
                keys: Some(d.keybind.to_owned()),
            }))
            .collect(),
    };
    vec![
        frame,
        from_table(w(Words::GroupConversation), &transcript_bindings_in(l)),
        from_table(w(Words::GroupComposer), &composer_bindings_in(l)),
        from_table(w(Words::GroupBrain), &brain_bindings_in(l)),
        from_table(w(Words::GroupDrive), &drive_bindings_in(l)),
        from_table(w(Words::GroupGovernance), &governance_bindings_in(l)),
        from_table(w(Words::GroupInbox), &notification_bindings_in(l)),
        from_table(w(Words::Settings), &super::bindings::bindings_in(l)),
        from_table(w(Words::GroupSignIn), &signin_bindings_in(l)),
        from_table(w(Words::GroupApprovals), &approvals_bindings_in(l)),
        from_table(w(Words::GroupArtifact), &artifact_bindings()),
    ]
}

fn matches(row: &ShortcutRow, query: &str) -> bool {
    query.is_empty()
        || row.action.to_lowercase().contains(query)
        || row.keys.as_deref().is_some_and(|k| {
            format(k, Platform::current())
                .to_lowercase()
                .contains(query)
        })
}

fn shortcut(
    (t, l): (&Tokens, Locale),
    key: String,
    r: &ShortcutRow,
    binding: &str,
    size: SizeClass,
) -> El {
    let said = format(binding, Platform::current());
    row()
        .key(key)
        .role("listitem")
        .label(Words::ShortcutLabel.say(l, &[("action", &r.action), ("keys", &said)]))
        .w_full()
        .min_h(row_height(t, size))
        .gap(t.layout.space.md)
        .center_y()
        .child(
            typography::body(t, size, r.action.clone())
                .grow(1.0)
                .shrink()
                .min_w(t.layout.space.none)
                .truncate()
                .a11y_hidden(),
        )
        .child(typography::meta(t, size, said).a11y_hidden())
}

pub(super) fn shortcuts<S: 'static>(
    t: &Tokens,
    (model, l): (&SettingsModel<'_>, Locale),
    size: SizeClass,
    host: SettingsHost<S>,
) -> El {
    let s = &t.layout.space;
    let query = model.search.text.trim().to_lowercase();
    let search = TextFieldProps::new("shortcut-search", Words::Search.text(l))
        .placeholder(Words::SearchHint.text(l))
        .view(t, model.search, host.search);
    let mut sheet = col().key("shortcut-sheet").w_full().gap(s.md).child(search);
    let mut any = false;
    for (g, group) in shortcut_groups_in(l).into_iter().enumerate() {
        let rows: Vec<El> = group
            .rows
            .iter()
            .enumerate()
            .filter(|(_, r)| matches(r, &query))
            .filter_map(|(i, r)| {
                let binding = r.keys.as_deref()?;
                Some(shortcut(
                    (t, l),
                    format!("shortcut-{g}-{i}"),
                    r,
                    binding,
                    size,
                ))
            })
            .collect();
        if rows.is_empty() {
            continue;
        }
        any = true;
        let list = col()
            .key(format!("shortcut-group-{g}"))
            .role("list")
            .label(group.title)
            .w_full()
            .children(super::layout::divided(
                t,
                &format!("shortcut-group-{g}"),
                rows,
            ));
        sheet = sheet.child(
            col()
                .key(format!("shortcuts-{g}"))
                .role("group")
                .label(group.title)
                .w_full()
                .min_w(s.none)
                .gap(s.xs)
                .child(
                    typography::section_title(t, size, group.title)
                        .key(format!("shortcuts-{g}-title"))
                        .a11y_hidden(),
                )
                .child(list),
        );
    }
    if !any {
        sheet = sheet.child(muted_line(
            t,
            "shortcuts-empty",
            Words::NoMatch.text(l),
            size,
        ));
    }
    sheet
}
