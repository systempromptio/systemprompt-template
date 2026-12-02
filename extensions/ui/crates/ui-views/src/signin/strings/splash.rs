//! The words of the splash's brand panel: the product's sign-in pitch,
//! adapted to the harness, and the build's foot line.

pub(crate) const PITCH_HEAD: &str = "One AI system, everywhere you work.";
pub(crate) const PITCH_LINES: [&str; 3] = [
    "Integrated. One sign-in and one policy across desktop, phone, web and terminal.",
    "Personal. Your models, your skills, your agents.",
    "Secure. Checked before it runs, recorded after.",
];

#[must_use]
pub(crate) fn brand_foot(version: &str) -> String {
    format!("Enterprise Demo {version} · Demo build, licensed by systemprompt.io")
}
