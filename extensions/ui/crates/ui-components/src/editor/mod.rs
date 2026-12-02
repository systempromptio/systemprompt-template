//! A spike (phase 3's gate): whether Rune carries a block document editor at
//! the size of a 50-page document. A document of blocks with inline runs and
//! a caret and anchor as (block, offset) pairs (`model`), a 1,500-block
//! fixture (`fixture`), the editor's state (`state`), the keys that cross
//! blocks (`keys`) and the view that builds only the mounted rows (`view`).
//! Built under test only: it has no caller in the product yet.

mod fixture;
mod keys;
mod model;
mod runs;
mod state;
mod view;

mod tests_budget;
mod tests_input;
mod tests_model;
