//! Whether the judge runs on its own. The profile's `judge.automatic`
//! switches every background judge spend; when it is off (development,
//! local), the Analysis pages draw the buttons that ask for a verdict, and
//! when it is on (production) verdicts simply arrive and the pages show
//! only the circles.

use systemprompt::manifest::Profile;

pub(crate) const fn automatic(profile: &Profile) -> bool {
    profile.judge.automatic
}
