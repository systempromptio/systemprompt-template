//! The product's wordmark as a vector shape: the code mark and the word
//! systemprompt, traced from the bridge's logo (bin/bridge/assets/logo.svg)
//! and drawn in code, so it takes the theme's colours in light and dark and
//! needs no image asset. Pages draw it large and very faint as a watermark;
//! it is decoration, hidden from readers.

use crate::theme::rune::{Color, El, FillRule, Path, Shape, canvas};

// Why: the logo's grid with its origin moved to the mark's top left and the
// trailing `.io` left off, so the word ends on the grid's right edge.
pub const WORDMARK_GRID: [f32; 2] = [598.0, 78.0];

// Why: the mark's two strokes (the slash and the chevron) as filled
// outlines, flat x, y pairs on the grid.
const MARK: &[&[&[f32]]] = &[
        &[
            &[
                67.1, 0.3, 51.3, 55.6, 45.0, 77.8, 56.0, 77.8, 71.9, 22.4, 78.2, 0.3,
            ],
        ],
        &[
            &[
                25.5, 13.6, 40.5, 13.6, 15.2, 39.0, 40.5, 64.4, 25.5, 64.4, 0.2, 39.0,
            ],
        ],
];

// Why: each letter's outlines; a letter with a counter (p, o) has a second
// outline the even-odd rule cuts out.
const LETTERS: &[&[&[f32]]] = &[
        &[
            &[
                118.8, 66.7, 85.6, 66.7, 85.6, 55.6, 107.7, 55.6, 107.7, 44.5, 85.6, 44.5, 85.6,
                11.3, 118.8, 11.3, 118.8, 22.4, 96.7, 22.4, 96.7, 33.5, 118.8, 33.5,
            ],
        ],
        &[
            &[
                205.4, 11.3, 205.4, 22.4, 183.2, 22.4, 183.2, 33.5, 205.4, 33.5, 205.4, 66.7, 172.2,
                66.7, 172.2, 55.6, 194.3, 55.6, 194.3, 44.5, 172.2, 44.5, 172.2, 11.3,
            ],
        ],
        &[
            &[
                246.6, 11.3, 246.6, 22.4, 235.6, 22.4, 235.6, 66.7, 224.5, 66.7, 224.5, 22.4, 213.2,
                22.4, 213.2, 11.3,
            ],
        ],
        &[
            &[
                287.9, 66.7, 254.7, 66.7, 254.7, 11.3, 287.9, 11.3, 287.9, 22.4, 265.8, 22.4, 265.8,
                33.5, 276.9, 33.5, 276.9, 44.5, 265.8, 44.5, 265.8, 55.6, 287.9, 55.6,
            ],
        ],
        &[
            &[
                310.1, 66.7, 299.0, 66.7, 299.0, 11.3, 310.1, 11.3, 310.1, 22.4, 321.1, 22.4, 321.1,
                11.3, 332.2, 11.3, 332.2, 66.7, 321.1, 66.7, 321.1, 33.5, 310.1, 33.5,
            ],
        ],
        &[
            &[
                354.4, 33.5, 365.4, 33.5, 365.4, 22.4, 354.4, 22.4,
            ],
            &[
                354.4, 66.7, 343.3, 66.7, 343.3, 11.3, 376.5, 11.3, 376.5, 44.5, 354.4, 44.5,
            ],
        ],
        &[
            &[
                442.9, 55.6, 454.0, 55.6, 454.0, 22.4, 442.9, 22.4,
            ],
            &[
                465.1, 66.7, 431.8, 66.7, 431.8, 11.3, 465.1, 11.3,
            ],
        ],
        &[
            &[
                487.2, 66.7, 476.1, 66.7, 476.1, 11.3, 487.2, 11.3, 487.2, 22.4, 498.3, 22.4, 498.3,
                11.3, 509.3, 11.3, 509.3, 66.7, 498.3, 66.7, 498.3, 33.5, 487.2, 33.5,
            ],
        ],
        &[
            &[
                531.5, 33.5, 542.5, 33.5, 542.5, 22.4, 531.5, 22.4,
            ],
            &[
                531.5, 66.7, 520.4, 66.7, 520.4, 11.3, 553.6, 11.3, 553.6, 44.5, 531.5, 44.5,
            ],
        ],
        &[
            &[
                586.8, 66.7, 575.8, 66.7, 575.8, 22.4, 564.7, 22.4, 564.7, 11.3, 597.9, 11.3, 597.9,
                22.4, 586.8, 22.4,
            ],
        ],
        &[
            &[
                161.1, 11.3, 150.0, 11.3, 150.0, 33.5, 138.9, 33.5, 138.9, 11.3, 127.9, 11.3, 127.9,
                33.5, 138.9, 44.5, 138.9, 66.7, 150.0, 66.7, 150.0, 44.5, 161.1, 33.5,
            ],
        ],
        &[
            &[
                420.8, 11.3, 387.6, 11.3, 387.6, 66.7, 398.6, 66.7, 398.6, 55.6, 409.7, 66.7, 420.8,
                66.7, 420.8, 55.6, 409.7, 44.5, 398.6, 44.5, 398.6, 22.4, 409.7, 22.4, 409.7, 44.5,
                420.8, 44.5,
            ],
        ],
];

fn outline(glyphs: &[&[&[f32]]], unit: f32) -> Path {
    let mut path = Path::new();
    for sub in glyphs.iter().flat_map(|g| g.iter()) {
        let mut points = sub.as_chunks::<2>().0.iter().map(|[x, y]| [x * unit, y * unit]);
        let Some(first) = points.next() else {
            continue;
        };
        path = path.move_to(first);
        for at in points {
            path = path.line_to(at);
        }
        path = path.close();
    }
    path
}

// Why: the wordmark `width` points wide at the logo's own proportions, the
// mark in `mark` and the word in `ink`; the caller picks both from its
// tokens (a watermark passes faint ones).
#[must_use]
pub fn wordmark(key: impl Into<String>, width: f32, ink: Color, mark: Color) -> El {
    let unit = width / WORDMARK_GRID[0];
    let height = WORDMARK_GRID[1] * unit;
    let shape = Shape::new()
        .fill_path_with(&outline(MARK, unit), FillRule::EvenOdd, mark)
        .fill_path_with(&outline(LETTERS, unit), FillRule::EvenOdd, ink);
    canvas(shape).key(key.into()).size(width, height).a11y_hidden()
}
