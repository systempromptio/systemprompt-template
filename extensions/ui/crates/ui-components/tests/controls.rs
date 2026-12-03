//! Headless element-tree tests for the control components. Each view is built
//! in Rune's test runtime with the installed theme's tokens, and the tests read
//! the accessibility tree (role, name, states, actions) and the element list
//! (focus, hover, motion), as a reader and the tour do.
#![cfg(test)]

#[path = "controls/harness.rs"]
mod harness;

#[path = "controls/button.rs"]
mod button;
#[path = "controls/checkbox.rs"]
mod checkbox;
#[path = "controls/icon_button.rs"]
mod icon_button;
#[path = "controls/pane_fit.rs"]
mod pane_fit;
#[path = "controls/pointer.rs"]
mod pointer;
#[path = "controls/radio.rs"]
mod radio;
#[path = "controls/select.rs"]
mod select;
#[path = "controls/switch.rs"]
mod switch;
#[path = "controls/tabs.rs"]
mod tabs;
#[path = "controls/text_field.rs"]
mod text_field;
