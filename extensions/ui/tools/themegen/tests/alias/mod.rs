//! The css alias table against the stylesheets: the template's token files
//! name nothing the table lacks, and every site token the table writes has
//! the site's own value in both schemes.

use std::collections::{BTreeMap, BTreeSet};

use systemprompt_theme_decl::{CssRow, Oklch, Rgba, css_table, resolve};

use crate::support::{
    SiteTokens, declarations, is_layout_constant, load_theme, read, template_token_files,
};

// Why: Site tokens whose generated text cannot equal the site's, each with the
// reason. An entry whose token now matches, or that names no site token, fails
// the test, so the list only shrinks.
const PARITY_EXCEPTIONS: &[(&str, &str)] = &[
    (
        "--sp-card-bg-gradient",
        "the site interpolates in oklch (`in oklch`); a declared gradient has no interpolation space",
    ),
    (
        "--sp-color-final-cta-gradient",
        "the site's dark value interpolates in oklch (`in oklch`); a declared gradient has no interpolation space",
    ),
    ("--sp-leading-normal", CONSOLE_SCALE),
    ("--sp-text-2xl", CONSOLE_SCALE),
    ("--sp-text-3xl", CONSOLE_SCALE),
    ("--sp-text-4xl", CONSOLE_SCALE),
    ("--sp-text-base", CONSOLE_SCALE),
    ("--sp-text-lg", CONSOLE_SCALE),
    ("--sp-text-md", CONSOLE_SCALE),
    ("--sp-text-sm", CONSOLE_SCALE),
    ("--sp-text-xl", CONSOLE_SCALE),
    ("--sp-text-xs", CONSOLE_SCALE),
];

const CONSOLE_SCALE: &str = "the console keeps its fixed data-tier scale for density (ruling F-D12 splits the console from the public site, which keeps its own fluid values)";

fn rows() -> Result<BTreeMap<String, CssRow>, String> {
    let theme = resolve(&load_theme("systemprompt")?).map_err(|e| e.to_string())?;
    let rows = css_table(&theme).map_err(|e| e.to_string())?;
    Ok(rows
        .into_iter()
        .map(|row| (row.name.as_str().to_owned(), row))
        .collect())
}

fn format_number(value: f64) -> String {
    let rounded = (value * 10_000.0).round() / 10_000.0;
    format!("{}", rounded + 0.0)
}

// Why: One token with its number formatting and length unit made canonical:
// rem is written as px at 16 px, zero lengths bare, at most four decimals.
fn normal_token(token: &str) -> String {
    let split = token
        .char_indices()
        .find(|(at, c)| {
            !(c.is_ascii_digit() || *c == '.' || (*at == 0 && (*c == '-' || *c == '+')))
        })
        .map_or(token.len(), |(at, _)| at);
    let (number, unit) = token.split_at(split);
    let Ok(mut value) = number.parse::<f64>() else {
        return token.to_ascii_lowercase();
    };
    let mut unit = unit.to_ascii_lowercase();
    if unit == "rem" {
        value *= 16.0;
        "px".clone_into(&mut unit);
    }
    if value == 0.0 && (unit == "px" || unit.is_empty()) {
        return "0".to_owned();
    }
    format!("{}{unit}", format_number(value))
}

// Why: Whitespace and quoting are not part of a value: a family name means
// the same quoted or bare, so quotes are dropped before comparing.
fn tokens(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    for ch in text.chars().filter(|c| *c != '"' && *c != '\'') {
        if ch.is_whitespace() || "(),/".contains(ch) {
            if !current.is_empty() {
                out.push(normal_token(&current));
                current.clear();
            }
            if !ch.is_whitespace() {
                out.push(ch.to_string());
            }
        } else {
            current.push(ch);
        }
    }
    if !current.is_empty() {
        out.push(normal_token(&current));
    }
    out
}

fn single_colour(tokens: &[String]) -> Option<([u8; 3], u32)> {
    let numbers = |slice: &[String]| -> Option<Vec<f64>> {
        slice
            .iter()
            .map(|token| token.parse::<f64>().ok())
            .collect()
    };
    let (channels, alpha) = match tokens {
        [function, open, l, c, h, close] if function == "oklch" && open == "(" && close == ")" => {
            (numbers(&[l.clone(), c.clone(), h.clone()])?, 1.0)
        },
        [function, open, l, c, h, slash, a, close]
            if function == "oklch" && open == "(" && slash == "/" && close == ")" =>
        {
            (
                numbers(&[l.clone(), c.clone(), h.clone()])?,
                a.parse().ok()?,
            )
        },
        _ => return None,
    };
    let colour = Rgba::from_oklch(Oklch(channels[0], channels[1], channels[2]), alpha);
    let thousandths = (colour.alpha * 1000.0).round();
    Some((colour.bytes(), thousandths as u32))
}

// Why: Equal after normalising, or, where the site reaches the colour through
// a var() or light-dark() chain, the same sRGB bytes and alpha.
fn same_value(generated: &str, site: &str) -> bool {
    let (ours, theirs) = (tokens(generated), tokens(site));
    ours == theirs
        || matches!((single_colour(&ours), single_colour(&theirs)), (Some(a), Some(b)) if a == b)
}

#[test]
fn table_covers_every_template_token() -> Result<(), String> {
    let rows = rows()?;
    let mut missing = BTreeSet::new();
    for path in template_token_files()? {
        for declaration in declarations(&read(&path)?) {
            if !is_layout_constant(&declaration.name) && !rows.contains_key(&declaration.name) {
                missing.insert(declaration.name);
            }
        }
    }
    let site = SiteTokens::load()?;
    missing.extend(
        site.names()
            .filter(|name| !is_layout_constant(name) && !rows.contains_key(*name))
            .cloned(),
    );
    let layout: Vec<&String> = rows
        .keys()
        .filter(|name| is_layout_constant(name))
        .collect();
    if missing.is_empty() && layout.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "not in the css table: {missing:?}; layout constants in the table: {layout:?}"
        ))
    }
}

#[test]
fn site_tokens_keep_the_site_values() -> Result<(), String> {
    let rows = rows()?;
    let site = SiteTokens::load()?;
    let names: BTreeSet<&String> = site
        .names()
        .filter(|name| !is_layout_constant(name))
        .collect();
    let exceptions: BTreeMap<&str, &str> = PARITY_EXCEPTIONS.iter().copied().collect();
    let mut problems = Vec::new();
    for name in &names {
        let Some(row) = rows.get(name.as_str()) else {
            problems.push(format!("{name}: not in the css table"));
            continue;
        };
        let mut differs = Vec::new();
        for (scheme, generated, dark) in [("light", &row.light, false), ("dark", &row.dark, true)] {
            let want = site.computed(name, dark)?;
            if !same_value(generated, &want) {
                differs.push(format!("{scheme}: generated {generated:?}, site {want:?}"));
            }
        }
        match (differs.is_empty(), exceptions.contains_key(name.as_str())) {
            (false, false) => problems.push(format!("{name}: {}", differs.join("; "))),
            (true, true) => problems.push(format!("{name}: matches the site, drop its exception")),
            _ => {},
        }
    }
    for name in exceptions.keys() {
        if !names.iter().any(|known| known.as_str() == *name) {
            problems.push(format!("{name}: exception names no site token"));
        }
    }
    if problems.is_empty() {
        Ok(())
    } else {
        Err(problems.join("\n"))
    }
}
