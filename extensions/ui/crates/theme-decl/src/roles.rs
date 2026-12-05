//! The colour roles of one scheme, grouped as the product paints them.
//!
//! A [`Scheme`] holds one value per role. Its groups are surface, text, icon,
//! border, interaction, accent, control, status (success, warning, danger,
//! info), diff, syntax, selection and scrollbar. A [`Role`] names one of
//! them as `group.name` (`status.tone.name` for the four status groups);
//! that string is the reference form a role value or a CSS alias uses.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use std::borrow::Cow;
use std::fmt;
use std::str::FromStr;

use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::{Deserialize, Serialize};

use crate::names::closed_set;

closed_set!(SurfaceRoles, SurfaceRole {
    app => App, panel => Panel, raised => Raised, sunken => Sunken,
    hover => Hover, active => Active, selected => Selected, overlay => Overlay,
});
closed_set!(TextRoles, TextRole {
    primary => Primary, secondary => Secondary, muted => Muted,
    disabled => Disabled, on_accent => OnAccent, accent => Accent,
});
closed_set!(IconRoles, IconRole {
    primary => Primary, secondary => Secondary, muted => Muted,
    accent => Accent, on_accent => OnAccent,
});
closed_set!(BorderRoles, BorderRole {
    subtle => Subtle, strong => Strong, divider => Divider, focus => Focus,
});
closed_set!(InteractionRoles, InteractionRole {
    hover => Hover, press => Press, selected => Selected, disabled => Disabled,
});
closed_set!(AccentRoles, AccentRole {
    base => Base, hover => Hover, active => Active, subtle => Subtle, fill => Fill,
});
closed_set!(ControlRoles, ControlRole {
    background => Background, foreground => Foreground, border => Border,
    placeholder => Placeholder, checked => Checked, on_checked => OnChecked, thumb => Thumb,
});
closed_set!(StatusRoles, StatusRole {
    fg => Fg, bg => Bg, border => Border, solid => Solid, on_solid => OnSolid,
});
closed_set!(StatusSet, Tone {
    success => Success, warning => Warning, danger => Danger, info => Info,
});
closed_set!(DiffRoles, DiffRole {
    added_bg => AddedBg, removed_bg => RemovedBg, added_fg => AddedFg,
    removed_fg => RemovedFg, hunk_bg => HunkBg,
});
closed_set!(SyntaxRoles, SyntaxRole {
    keyword => Keyword, string => String, comment => Comment, function => Function,
    type_name => TypeName, number => Number, constant => Constant, operator => Operator,
    punctuation => Punctuation, variable => Variable, property => Property, tag => Tag,
    attribute => Attribute,
});
closed_set!(SelectionRoles, SelectionRole { background => Background });
closed_set!(ScrollbarRoles, ScrollbarRole {
    thumb => Thumb, thumb_hover => ThumbHover, track => Track,
});

/// Every colour role of one scheme (light or dark), one value each.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Scheme<V> {
    pub surface: SurfaceRoles<V>,
    pub text: TextRoles<V>,
    pub icon: IconRoles<V>,
    pub border: BorderRoles<V>,
    pub interaction: InteractionRoles<V>,
    pub accent: AccentRoles<V>,
    pub control: ControlRoles<V>,
    pub status: StatusSet<StatusRoles<V>>,
    pub diff: DiffRoles<V>,
    pub syntax: SyntaxRoles<V>,
    pub selection: SelectionRoles<V>,
    pub scrollbar: ScrollbarRoles<V>,
}

/// One colour role, written `group.name` in a theme file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub enum Role {
    Surface(SurfaceRole),
    Text(TextRole),
    Icon(IconRole),
    Border(BorderRole),
    Interaction(InteractionRole),
    Accent(AccentRole),
    Control(ControlRole),
    Status(Tone, StatusRole),
    Diff(DiffRole),
    Syntax(SyntaxRole),
    Selection(SelectionRole),
    Scrollbar(ScrollbarRole),
}

impl Role {
    #[must_use]
    pub fn all() -> Vec<Self> {
        let mut roles: Vec<Self> = Vec::new();
        roles.extend(SurfaceRole::ALL.iter().copied().map(Self::Surface));
        roles.extend(TextRole::ALL.iter().copied().map(Self::Text));
        roles.extend(IconRole::ALL.iter().copied().map(Self::Icon));
        roles.extend(BorderRole::ALL.iter().copied().map(Self::Border));
        roles.extend(InteractionRole::ALL.iter().copied().map(Self::Interaction));
        roles.extend(AccentRole::ALL.iter().copied().map(Self::Accent));
        roles.extend(ControlRole::ALL.iter().copied().map(Self::Control));
        for tone in Tone::ALL {
            roles.extend(
                StatusRole::ALL
                    .iter()
                    .map(|role| Self::Status(*tone, *role)),
            );
        }
        roles.extend(DiffRole::ALL.iter().copied().map(Self::Diff));
        roles.extend(SyntaxRole::ALL.iter().copied().map(Self::Syntax));
        roles.extend(SelectionRole::ALL.iter().copied().map(Self::Selection));
        roles.extend(ScrollbarRole::ALL.iter().copied().map(Self::Scrollbar));
        roles
    }

    fn parse(text: &str) -> Option<Self> {
        let (group, rest) = text.split_once('.')?;
        Some(match group {
            "surface" => Self::Surface(SurfaceRole::from_name(rest)?),
            "text" => Self::Text(TextRole::from_name(rest)?),
            "icon" => Self::Icon(IconRole::from_name(rest)?),
            "border" => Self::Border(BorderRole::from_name(rest)?),
            "interaction" => Self::Interaction(InteractionRole::from_name(rest)?),
            "accent" => Self::Accent(AccentRole::from_name(rest)?),
            "control" => Self::Control(ControlRole::from_name(rest)?),
            "status" => {
                let (tone, name) = rest.split_once('.')?;
                Self::Status(Tone::from_name(tone)?, StatusRole::from_name(name)?)
            },
            "diff" => Self::Diff(DiffRole::from_name(rest)?),
            "syntax" => Self::Syntax(SyntaxRole::from_name(rest)?),
            "selection" => Self::Selection(SelectionRole::from_name(rest)?),
            "scrollbar" => Self::Scrollbar(ScrollbarRole::from_name(rest)?),
            _ => return None,
        })
    }
}

impl<V> Scheme<V> {
    #[must_use]
    pub const fn get(&self, role: Role) -> &V {
        match role {
            Role::Surface(key) => self.surface.get(key),
            Role::Text(key) => self.text.get(key),
            Role::Icon(key) => self.icon.get(key),
            Role::Border(key) => self.border.get(key),
            Role::Interaction(key) => self.interaction.get(key),
            Role::Accent(key) => self.accent.get(key),
            Role::Control(key) => self.control.get(key),
            Role::Status(tone, key) => self.status.get(tone).get(key),
            Role::Diff(key) => self.diff.get(key),
            Role::Syntax(key) => self.syntax.get(key),
            Role::Selection(key) => self.selection.get(key),
            Role::Scrollbar(key) => self.scrollbar.get(key),
        }
    }

    pub fn try_map<W, E>(
        &self,
        mut f: impl FnMut(Role, &V) -> Result<W, E>,
    ) -> Result<Scheme<W>, E> {
        Ok(Scheme {
            surface: self.surface.try_map(|k, v| f(Role::Surface(k), v))?,
            text: self.text.try_map(|k, v| f(Role::Text(k), v))?,
            icon: self.icon.try_map(|k, v| f(Role::Icon(k), v))?,
            border: self.border.try_map(|k, v| f(Role::Border(k), v))?,
            interaction: self
                .interaction
                .try_map(|k, v| f(Role::Interaction(k), v))?,
            accent: self.accent.try_map(|k, v| f(Role::Accent(k), v))?,
            control: self.control.try_map(|k, v| f(Role::Control(k), v))?,
            status: self
                .status
                .try_map(|tone, set| set.try_map(|k, v| f(Role::Status(tone, k), v)))?,
            diff: self.diff.try_map(|k, v| f(Role::Diff(k), v))?,
            syntax: self.syntax.try_map(|k, v| f(Role::Syntax(k), v))?,
            selection: self.selection.try_map(|k, v| f(Role::Selection(k), v))?,
            scrollbar: self.scrollbar.try_map(|k, v| f(Role::Scrollbar(k), v))?,
        })
    }
}

impl fmt::Display for Role {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Surface(key) => write!(f, "surface.{key}"),
            Self::Text(key) => write!(f, "text.{key}"),
            Self::Icon(key) => write!(f, "icon.{key}"),
            Self::Border(key) => write!(f, "border.{key}"),
            Self::Interaction(key) => write!(f, "interaction.{key}"),
            Self::Accent(key) => write!(f, "accent.{key}"),
            Self::Control(key) => write!(f, "control.{key}"),
            Self::Status(tone, key) => write!(f, "status.{tone}.{key}"),
            Self::Diff(key) => write!(f, "diff.{key}"),
            Self::Syntax(key) => write!(f, "syntax.{key}"),
            Self::Selection(key) => write!(f, "selection.{key}"),
            Self::Scrollbar(key) => write!(f, "scrollbar.{key}"),
        }
    }
}

/// A role reference that names no role.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0:?} names no colour role")]
pub struct UnknownRole(pub String);

impl FromStr for Role {
    type Err = UnknownRole;

    fn from_str(text: &str) -> Result<Self, UnknownRole> {
        Self::parse(text).ok_or_else(|| UnknownRole(text.to_owned()))
    }
}

impl TryFrom<String> for Role {
    type Error = UnknownRole;

    fn try_from(text: String) -> Result<Self, UnknownRole> {
        Self::parse(&text).ok_or(UnknownRole(text))
    }
}

impl From<Role> for String {
    fn from(role: Role) -> Self {
        role.to_string()
    }
}

impl JsonSchema for Role {
    fn schema_name() -> Cow<'static, str> {
        Cow::Borrowed("Role")
    }

    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        let names: Vec<String> = Self::all().iter().map(ToString::to_string).collect();
        json_schema!({ "type": "string", "enum": names })
    }
}
