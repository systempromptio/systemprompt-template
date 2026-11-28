//! The pure part of the pickers: matching a query against an option's words,
//! moving the keyboard highlight, and the compact context-size label a model
//! row shows.

pub fn matches(query: &str, fields: &[&str]) -> bool {
    let haystack = fields
        .iter()
        .map(|field| field.to_lowercase())
        .collect::<Vec<_>>()
        .join(" ");
    query
        .split_whitespace()
        .all(|word| haystack.contains(&word.to_lowercase()))
}

pub fn step(current: Option<usize>, len: usize, delta: isize) -> Option<usize> {
    if len == 0 {
        return None;
    }
    let Some(current) = current.filter(|index| *index < len) else {
        return Some(if delta < 0 { len - 1 } else { 0 });
    };
    let wrapped = (current as isize + delta).rem_euclid(len as isize);
    Some(wrapped as usize)
}

/// The highlight a list of `len` rows starts with: `current` when it is still
/// a row, the last row when the list ends before it, the first row when
/// nothing was highlighted.
pub fn initial(current: Option<usize>, len: usize) -> Option<usize> {
    let last = len.checked_sub(1)?;
    Some(current.map_or(0, |index| index.min(last)))
}

/// A token count as a short label.
///
/// Plain under a thousand, then whole thousands, then millions to one decimal,
/// each rounded to nearest. A count that would round to a thousand thousands
/// is shown in millions.
pub fn context_size(tokens: u32, thousand: &str, million: &str) -> Option<String> {
    const THOUSAND: u64 = 1_000;
    const TENTH_OF_A_MILLION: u64 = 100_000;
    let value = u64::from(tokens);
    if value == 0 {
        return None;
    }
    if value < THOUSAND {
        return Some(value.to_string());
    }
    let thousands = (value + THOUSAND / 2) / THOUSAND;
    if thousands < THOUSAND {
        return Some(format!("{thousands}{thousand}"));
    }
    let tenths = (value + TENTH_OF_A_MILLION / 2) / TENTH_OF_A_MILLION;
    let (whole, tenth) = (tenths / 10, tenths % 10);
    if tenth == 0 {
        Some(format!("{whole}{million}"))
    } else {
        Some(format!("{whole}.{tenth}{million}"))
    }
}
