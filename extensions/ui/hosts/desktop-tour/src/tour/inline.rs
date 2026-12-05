//! The inline artifact scripts: the first session with the agent's table,
//! chart or form drawn in its transcript, in the frame view, at every size
//! class; the compact cell is the phone-width window.

use systemprompt_ui_tour::Script;

use super::conversation::{DESKTOP, at};
use crate::frame_app::{FrameApp, seed_inline};

pub(super) const INLINE_TABLE: Script<FrameApp> = at(seed_inline::table_folded, DESKTOP, &[]);
pub(super) const INLINE_TABLE_SORTED: Script<FrameApp> =
    at(seed_inline::table_sorted, DESKTOP, &[]);
pub(super) const INLINE_FORM: Script<FrameApp> = at(seed_inline::form_draft, DESKTOP, &[]);
pub(super) const INLINE_CHART: Script<FrameApp> = at(seed_inline::chart_folded, DESKTOP, &[]);
pub(super) const INLINE_COUNT_LIST: Script<FrameApp> = at(seed_inline::count_list, DESKTOP, &[]);
pub(super) const INLINE_COMPACT: Script<FrameApp> = at(seed_inline::table_folded, DESKTOP, &[]);
