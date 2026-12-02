//! A zone picker drawn: a search field over a list of IANA zones, the
//! stored zone chosen, a stored zone the list does not hold kept as an
//! option of its own and marked so, and a line when the search matches
//! nothing. Up and Down in the field move the active zone, Return chooses
//! it. The list shows a window of rows around the active one.

use super::strings::ZoneWords;
use super::{matching, selected, zone_options};
use crate::list_row::ListRow;
use crate::locale::{Catalogue, Locale};
use crate::size_class::SizeClass;
use crate::text_field::TextFieldProps;
use crate::theme::Tokens;
use crate::theme::rune::{El, Key, KeyEvent, TextEdit, col};
use crate::typography::caption;

// Why: how many zones show at once; the window follows the active one.
const VISIBLE: usize = 8;

/// The caller's record of a picker: what is typed and which match is
/// active.
#[derive(Debug, Clone, Default)]
pub struct ZoneState {
    pub search: TextEdit,
    pub active: usize,
}

/// A searchable list of the zones the caller passes in.
pub struct ZonePicker<'a, S> {
    key: String,
    label: String,
    zones: &'a [&'a str],
    stored: &'a str,
    locale: Locale,
    class: SizeClass,
    disabled: bool,
    access: fn(&mut S) -> &mut ZoneState,
    choose: fn(&mut S, &str),
}

impl<'a, S: 'static> ZonePicker<'a, S> {
    pub fn new(
        key: impl Into<String>,
        label: impl Into<String>,
        access: fn(&mut S) -> &mut ZoneState,
        choose: fn(&mut S, &str),
    ) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            zones: &[],
            stored: "",
            locale: Locale::En,
            class: SizeClass::Regular,
            disabled: false,
            access,
            choose,
        }
    }

    // Why: the zones to offer, the caller's own list, and the zone the
    // schedule holds now, listed or not.
    #[must_use]
    pub const fn zones(mut self, zones: &'a [&'a str], stored: &'a str) -> Self {
        self.zones = zones;
        self.stored = stored;
        self
    }

    #[must_use]
    pub const fn locale(mut self, locale: Locale) -> Self {
        self.locale = locale;
        self
    }

    #[must_use]
    pub const fn size_class(mut self, class: SizeClass) -> Self {
        self.class = class;
        self
    }

    #[must_use]
    pub const fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn build(self, t: &Tokens, state: &ZoneState) -> El {
        let options = zone_options(self.stored, self.zones);
        let chosen = selected(self.stored, &options);
        let shown = matching(&options, &state.search.text);
        let active = state.active.min(shown.len().saturating_sub(1));
        let (access, choose) = (self.access, self.choose);
        let keys: Vec<String> = shown.iter().map(|i| options[*i].clone()).collect();
        let field = TextFieldProps::new(format!("{}-search", self.key), self.label.clone())
            .labelless()
            .placeholder(ZoneWords::Search.text(self.locale))
            .leading_icon(t.kit.glyph.search)
            .disabled(self.disabled)
            .view_with(
                t,
                &state.search,
                move |s: &mut S| &mut access(s).search,
                move |input| {
                    input
                        .on_change(move |s: &mut S, _| access(s).active = 0)
                        .on_key(move |s: &mut S, ev: &KeyEvent, _| {
                            let len = keys.len();
                            let picker = access(s);
                            let now = picker.active.min(len.saturating_sub(1));
                            match ev.key {
                                Key::Down => picker.active = (now + 1).min(len.saturating_sub(1)),
                                Key::Up => picker.active = now.saturating_sub(1),
                                Key::Enter => match keys.get(now) {
                                    Some(zone) => choose(s, zone),
                                    None => return false,
                                },
                                _ => return false,
                            }
                            true
                        })
                },
            );
        let mut list = col()
            .key(format!("{}-list", self.key))
            .role("listbox")
            .label(ZoneWords::List.text(self.locale))
            .w_full();
        if shown.is_empty() {
            let line = ZoneWords::NoMatch.say(self.locale, &[("search", state.search.text.trim())]);
            list = list.child(caption(t, self.class, line).key(format!("{}-none", self.key)));
        }
        let from = active
            .saturating_sub(VISIBLE / 2)
            .min(shown.len().saturating_sub(VISIBLE));
        for (place, index) in shown.iter().enumerate().skip(from).take(VISIBLE) {
            let zone = options[*index].clone();
            let mut option = ListRow::new(format!("{}-zone-{index}", self.key), zone.clone())
                .selected(chosen == Some(*index))
                .disabled(self.disabled)
                .size_class(self.class);
            let unlisted = !self.zones.contains(&zone.as_str());
            if unlisted {
                option = option.meta(ZoneWords::Unlisted.text(self.locale));
            }
            let mut row = option.on_press(move |s: &mut S| choose(s, &zone)).build(t);
            if unlisted {
                row = row.description(ZoneWords::Unlisted.text(self.locale));
            }
            if place == active {
                row = row.fill(t.colors.selection);
            }
            list = list.child(row);
        }
        col()
            .key(self.key)
            .role("group")
            .label(self.label)
            .w_full()
            .gap(t.layout.space.xs)
            .child(field)
            .child(list)
    }
}

impl<S> std::fmt::Debug for ZonePicker<'_, S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ZonePicker")
            .field("key", &self.key)
            .field("label", &self.label)
            .field("stored", &self.stored)
            .finish_non_exhaustive()
    }
}
