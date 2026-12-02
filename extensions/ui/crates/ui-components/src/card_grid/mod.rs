//! How many columns a card grid takes: as many as fit at the minimum column
//! width with the gap between them, at least one, and the width each gets.

#[cfg(test)]
mod tests;

#[must_use]
pub fn columns(width: f32, min: f32, gap: f32) -> (usize, f32) {
    let fit = ((width + gap) / (min + gap)).floor();
    let count = if fit.is_finite() && fit >= 1.0 {
        fit as usize
    } else {
        1
    };
    let gaps = gap * (count as f32 - 1.0);
    (count, ((width - gaps) / count as f32).max(0.0))
}
