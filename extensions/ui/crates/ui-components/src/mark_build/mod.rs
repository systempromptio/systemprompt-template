//! The systemprompt.io mark building itself: the timeline as data
//! ([`timeline`]) and the mark drawn in its pieces on it ([`draw`]).

mod draw;
mod timeline;

pub use draw::{Play, mark, name_reveal, opening, piece_key};
pub use timeline::{
    BUILT, CYCLE, Key, MOMENTS, Moment, PIECES, Part, Pose, REST, REST_HOLD, TOTAL, frame,
    frame_on, loop_keys, looped, moment,
};
