//! The pointer's shape over each kind of primitive (native bar N7).
//!
//! Rune already gives most of it: a text field shows the I-beam, selectable
//! text the I-beam with the hand over its links, a disabled control the arrow,
//! and a pressable element the arrow unless a view calls `Cx::press_cursor`.
//! The kit names the shapes it sets itself here, so no view sets a cursor.

use crate::theme::rune::Cursor;

// Why: buttons, rows, tabs, chips, menu items and toggles keep the arrow, as
// native Windows and macOS controls do; a hand over a button is a web habit.
// So the kit never calls `Cx::press_cursor`, and Rune's default stands.
pub const PRESS: Cursor = Cursor::Default;

pub const TEXT: Cursor = Cursor::Text;

pub const LINK: Cursor = Cursor::Pointer;

pub const RESIZE_COLUMN: Cursor = Cursor::ResizeColumn;

pub const RESIZE_ROW: Cursor = Cursor::ResizeRow;
