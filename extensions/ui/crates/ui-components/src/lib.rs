//! Components for the native UI on rune-kit, built on systemprompt-ui-theme.

pub mod action_sheet;
pub mod ambient;
pub mod anchored_popover;
pub mod avatar;
pub mod button;
pub mod card;
pub mod card_grid;
pub mod chart;
pub mod checkbox;
pub mod chip;
pub mod code;
pub mod composer;
pub mod contrast;
pub mod dashboard_grid;
pub mod data_list;
pub mod date_time;
pub mod dialog;
pub mod diff;
pub mod dock_frame;
pub mod drag_list;
pub mod drawer;
pub mod drawer_tabs;
pub mod editor;
pub mod effects;
pub mod empty_state;
pub mod environment;
pub mod feedback;
pub mod flyout;
pub mod focus;
pub mod form;
pub mod freshness;
pub mod glyphs;
pub mod graph;
pub mod grouped;
pub mod icon_button;
pub mod image_view;
pub mod indicators;
pub mod layout;
pub mod list_row;
pub mod locale;
pub mod margin_mark;
pub mod mark_build;
pub mod markdown;
pub mod mention_field;
pub mod menu;
pub mod motion;
pub mod multiselect;
pub mod notice;
pub mod page;
pub mod page_head;
pub mod palette;
pub mod pointer;
pub mod popover;
pub mod qr;
pub mod radio;
pub mod reference;
pub mod row_editor;
pub mod scroll;
pub mod select;
pub mod sheet_dialog;
pub mod shortcut;
pub mod size_class;
pub mod skeleton;
pub mod snippet;
pub mod split;
pub mod stat_tiles;
pub mod surface;
pub mod switch;
pub mod table;
pub mod tabs;
pub mod text_field;
pub mod toast;
pub mod toolbar;
pub mod tooltip;
pub mod typography;
pub mod zone_picker;

pub use systemprompt_ui_theme as theme;

#[macro_export]
macro_rules! opaque_debug {
    ($ty:ident $(<$($g:tt),+>)? $(; $($p:ident),+)?) => {
        impl $(<$($p),+>)? ::core::fmt::Debug for $ty $(<$($g),+>)? {
            fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                f.debug_struct(stringify!($ty)).finish_non_exhaustive()
            }
        }
    };
}
