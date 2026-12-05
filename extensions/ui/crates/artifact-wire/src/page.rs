//! The page around the island: the whole body drawn as plain HTML, so the
//! document reads in any browser with no network access and no script.
//!
//! The content security policy allows nothing but the page's own style and
//! script and `data:` images. A url or document image draws its alt text.

use crate::KeptArtifact;
use crate::body::{Block, BlockSpan, Body, Cell, FieldControl, ImageSource, Polarity, Tile};
use crate::error::WireError;
use crate::html::island;
use crate::page_css::STYLE;
use crate::page_js::SCRIPT;

const POLICY: &str =
    "default-src 'none'; style-src 'unsafe-inline'; script-src 'unsafe-inline'; img-src data:";

pub fn page(a: &KeptArtifact) -> Result<String, WireError> {
    let data = island(a)?;
    let mut out = String::new();
    out.push_str("<!doctype html>\n<html><head><meta charset=\"utf-8\">");
    out.push_str("<meta http-equiv=\"Content-Security-Policy\" content=\"");
    out.push_str(POLICY);
    out.push_str("\"><meta name=\"viewport\" content=\"width=device-width\"><title>");
    out.push_str(&esc(&a.title));
    out.push_str("</title><style>");
    out.push_str(STYLE);
    out.push_str("</style>");
    out.push_str(&data);
    out.push_str("</head><body><main><h1>");
    out.push_str(&esc(&a.title));
    out.push_str("</h1>");
    if let Some(at) = &a.refreshed_at {
        out.push_str(&format!("<p class=\"fresh\">{}</p>", esc(at)));
    }
    body(&mut out, &a.body);
    out.push_str("</main><script>");
    out.push_str(SCRIPT);
    out.push_str("</script></body></html>\n");
    Ok(out)
}

pub(crate) fn esc(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            other => out.push(other),
        }
    }
    out
}

fn body(out: &mut String, body: &Body) {
    match body {
        Body::Text { markdown } => {
            out.push_str(&format!("<pre class=\"text\">{}</pre>", esc(markdown)))
        },
        Body::Table { columns, rows } => {
            out.push_str("<table class=\"sortable\"><thead><tr>");
            for column in columns {
                let class = if column.numeric { " class=\"num\"" } else { "" };
                out.push_str(&format!("<th{class}>{}</th>", esc(&column.label)));
            }
            out.push_str("</tr></thead><tbody>");
            for row in rows {
                out.push_str("<tr>");
                for cell in row {
                    let class = if matches!(cell, Cell::Number(_)) {
                        " class=\"num\""
                    } else {
                        ""
                    };
                    out.push_str(&format!("<td{class}>{}</td>", esc(&cell.shown())));
                }
                out.push_str("</tr>");
            }
            out.push_str("</tbody></table>");
        },
        Body::List { items } => {
            out.push_str("<ul class=\"list\">");
            for item in items {
                let mark = match item.done {
                    Some(true) => "<input type=\"checkbox\" checked disabled> ",
                    Some(false) => "<input type=\"checkbox\" disabled> ",
                    None => "",
                };
                out.push_str(&format!("<li>{mark}<span>{}</span>", esc(&item.title)));
                if let Some(detail) = &item.detail {
                    out.push_str(&format!("<small>{}</small>", esc(detail)));
                }
                out.push_str("</li>");
            }
            out.push_str("</ul>");
        },
        Body::Chart {
            series,
            x_label,
            y_label,
            ..
        } => chart(out, series, x_label.as_deref(), y_label.as_deref()),
        Body::Form {
            fields,
            submit_label,
        } => {
            out.push_str("<form class=\"form\">");
            for field in fields {
                let control = match &field.kind {
                    FieldControl::Multiline => "<textarea disabled></textarea>".to_owned(),
                    FieldControl::Checkbox => "<input type=\"checkbox\" disabled>".to_owned(),
                    FieldControl::Number => "<input type=\"number\" disabled>".to_owned(),
                    FieldControl::Text => "<input type=\"text\" disabled>".to_owned(),
                    FieldControl::Select { options } => {
                        let shown: String = options
                            .iter()
                            .map(|o| format!("<option>{}</option>", esc(o)))
                            .collect();
                        format!("<select disabled>{shown}</select>")
                    },
                };
                out.push_str(&format!(
                    "<label><span>{}</span>{control}</label>",
                    esc(&field.label)
                ));
            }
            if let Some(label) = submit_label {
                out.push_str(&format!(
                    "<button type=\"button\" disabled>{}</button>",
                    esc(label)
                ));
            }
            out.push_str("</form>");
        },
        Body::Metrics { tiles } => {
            out.push_str("<dl class=\"tiles\">");
            for tile in tiles {
                metric(out, tile);
            }
            out.push_str("</dl>");
        },
        Body::Dashboard { blocks } => {
            out.push_str("<div class=\"grid\">");
            for block in blocks {
                dashboard_block(out, block);
            }
            out.push_str("</div>");
        },
        Body::Image {
            source,
            alt,
            caption,
            ..
        } => image(out, source, alt, caption.as_deref()),
    }
}

fn chart(out: &mut String, series: &[crate::body::Series], x: Option<&str>, y: Option<&str>) {
    let top = series
        .iter()
        .flat_map(|s| s.points.iter().map(|p| p.value.abs()))
        .fold(0.0_f64, f64::max);
    out.push_str("<table class=\"chart\">");
    if x.is_some() || y.is_some() {
        out.push_str(&format!(
            "<caption>{} / {}</caption>",
            esc(x.unwrap_or_default()),
            esc(y.unwrap_or_default())
        ));
    }
    for one in series {
        out.push_str(&format!(
            "<tr><th colspan=\"3\">{}</th></tr>",
            esc(&one.name)
        ));
        for point in &one.points {
            out.push_str(&format!(
                "<tr><td>{}</td><td class=\"num\">{}</td><td><meter min=\"0\" max=\"{top}\" value=\"{}\"></meter></td></tr>",
                esc(&point.label),
                point.value,
                point.value.abs()
            ));
        }
    }
    out.push_str("</table>");
}

fn metric(out: &mut String, tile: &Tile) {
    out.push_str(&format!(
        "<div class=\"tile\"><dt>{}</dt><dd>{}",
        esc(&tile.label),
        esc(&tile.value.shown())
    ));
    if let Some(unit) = &tile.unit {
        out.push_str(&format!(" <span class=\"unit\">{}</span>", esc(unit)));
    }
    if let Some(change) = tile.delta {
        let tone = match (tile.good_when, change.partial_cmp(&0.0)) {
            (Some(Polarity::Higher), Some(std::cmp::Ordering::Greater))
            | (Some(Polarity::Lower), Some(std::cmp::Ordering::Less)) => "good",
            (Some(_), Some(std::cmp::Ordering::Greater | std::cmp::Ordering::Less)) => "bad",
            _ => "neutral",
        };
        let sign = if change > 0.0 { "+" } else { "" };
        out.push_str(&format!(
            " <span class=\"delta {tone}\">{sign}{change}</span>"
        ));
    }
    out.push_str("</dd></div>");
}

fn dashboard_block(out: &mut String, block: &Block) {
    let span = match block.span {
        BlockSpan::One => "one",
        BlockSpan::Two => "two",
        BlockSpan::Full => "full",
    };
    out.push_str(&format!("<section class=\"block {span}\">"));
    if let Some(title) = &block.title {
        out.push_str(&format!("<h2>{}</h2>", esc(title)));
    }
    if !matches!(block.body, Body::Dashboard { .. }) {
        body(out, &block.body);
    }
    out.push_str("</section>");
}

fn image(out: &mut String, source: &ImageSource, alt: &str, caption: Option<&str>) {
    out.push_str("<figure class=\"image\">");
    match source {
        ImageSource::Inline { media_type, base64 } if safe_inline(media_type, base64) => {
            out.push_str(&format!(
                "<img src=\"data:{media_type};base64,{base64}\" alt=\"{}\">",
                esc(alt)
            ));
        },
        _ => out.push_str(&format!(
            "<div class=\"alt\" role=\"img\" aria-label=\"{0}\">{0}</div>",
            esc(alt)
        )),
    }
    if let Some(caption) = caption {
        out.push_str(&format!("<figcaption>{}</figcaption>", esc(caption)));
    }
    out.push_str("</figure>");
}

fn safe_inline(media_type: &str, base64: &str) -> bool {
    media_type.strip_prefix("image/").is_some_and(|sub| {
        !sub.is_empty()
            && sub
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'+' || b == b'-' || b == b'.')
    }) && base64
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b == b'+' || b == b'/' || b == b'=')
}
