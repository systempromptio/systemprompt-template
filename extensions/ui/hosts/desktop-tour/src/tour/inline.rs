//! The inline artifact scripts: the first session with the agent's table,
//! chart or form drawn in its transcript, in the frame view, at every size
//! class and in a window as narrow as a phone's.

use systemprompt_ui_tour::Script;

use super::conversation::{DESKTOP, at};
use crate::frame_app::{FrameApp, seed_inline};

// Why: a window as wide as a phone, so the regular cell is itself the
// phone's layout, as the walk's narrow window is for the header.
const PHONE: (f32, f32) = (400.0, 800.0);

pub(super) const INLINE_TABLE: Script<FrameApp> = at(seed_inline::table_folded, DESKTOP, &[]);
pub(super) const INLINE_TABLE_SORTED: Script<FrameApp> =
    at(seed_inline::table_sorted, DESKTOP, &[]);
pub(super) const INLINE_FORM: Script<FrameApp> = at(seed_inline::form_draft, DESKTOP, &[]);
pub(super) const INLINE_CHART: Script<FrameApp> = at(seed_inline::chart_folded, DESKTOP, &[]);
pub(super) const INLINE_COUNT_LIST: Script<FrameApp> = at(seed_inline::count_list, DESKTOP, &[]);
pub(super) const INLINE_COMPACT: Script<FrameApp> = at(seed_inline::table_folded, PHONE, &[]);
