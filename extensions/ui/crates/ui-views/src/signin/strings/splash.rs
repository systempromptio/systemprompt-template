//! The words of the splash's brand panel: the bridge's sign-in pitch,
//! adapted to the harness, and the build's foot line.

pub const PITCH_HEAD: &str = "Govern every agent session.";
pub const PITCH_LINES: [&str; 3] = [
    "One instance holds the policy for every session on this device.",
    "Every tool call is checked against it before it runs.",
    "Every decision is audited, from who asked to what it cost.",
];

#[must_use]
pub fn brand_foot(version: &str) -> String {
    format!("Enterprise Demo {version} · Demo build, licensed by systemprompt.io")
}
