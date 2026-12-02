//! A project with enough sessions to fill the sidebar: seventeen over
//! today, yesterday and the week before, for the density rules.

use systemprompt_harness::client::screen::sidebar::DayBucket;

use super::FrameApp;
use super::seed::{known, listed};

const TITLES: [&str; 17] = [
    "Fix the login flow",
    "Write the release notes",
    "Review the sync errors",
    "Plan the phone build",
    "Audit the gateway routes",
    "Draft the pricing page",
    "Tune the retry policy",
    "Migrate the session store",
    "Map the approval flow",
    "Trim the bundle size",
    "Profile the cold start",
    "Port the theme tokens",
    "Check the contrast ratios",
    "Rename the billing module",
    "Write the upgrade guide",
    "Sort the flaky tests",
    "Index the audit table",
];

pub fn many() -> FrameApp {
    let mut app = listed();
    app.sessions = TITLES
        .iter()
        .zip(1u64..)
        .map(|(title, n)| {
            let day = match n {
                1..=4 => DayBucket::Today,
                5..=9 => DayBucket::Yesterday,
                _ => DayBucket::PreviousWeek,
            };
            known(n, title, None, day, n == 2)
        })
        .collect();
    app.sidebar = app.rows();
    app
}
