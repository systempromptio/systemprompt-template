//! A drawer at the window's size class: at Compact a side region is a
//! full-screen layer over the chat, so its panel takes the window's width.

use super::Drawer;
use crate::size_class::SizeClass;

impl<S: 'static> Drawer<S> {
    #[must_use]
    pub const fn at_size(self, size: SizeClass, window_width: f32) -> Self {
        match size.side_width(window_width) {
            Some(width) => self.width(width),
            None => self,
        }
    }
}
