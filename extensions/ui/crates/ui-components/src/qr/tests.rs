//! The pairing code's matrix: encoded, square, and its runs the dark modules.

use super::{QrMatrix, QrView};
use crate::row_editor::harness::{field, find, node, runtime, tokens};

#[test]
fn a_pairing_link_encodes_to_a_square_grid() {
    let matrix = QrMatrix::encode("sp-pair://host:8080/abc123").expect("encodes");
    assert!(matrix.width() >= 21);
    assert_eq!((matrix.width() - 21) % 4, 0);
    assert!(matrix.is_dark(0, 0), "a finder pattern starts the grid");
    assert!(!matrix.is_dark(matrix.width(), 0));
}

#[test]
fn the_runs_cover_exactly_the_dark_modules() {
    let matrix = QrMatrix::encode("hello").expect("encodes");
    for y in 0..matrix.width() {
        let mut dark = vec![false; matrix.width()];
        for (start, len) in matrix.runs(y) {
            dark[start..start + len].fill(true);
        }
        let want: Vec<bool> = (0..matrix.width()).map(|x| matrix.is_dark(x, y)).collect();
        assert_eq!(dark, want, "row {y}");
    }
}

#[test]
fn too_much_text_encodes_to_nothing() {
    assert!(QrMatrix::encode(&"x".repeat(8000)).is_none());
}

#[test]
fn the_code_is_one_named_image() {
    let rt = runtime((), |(), _| {
        QrView::new("pair", "sp-pair://abc")
            .label("Pairing code")
            .build(tokens())
    });
    let tree = rt.accessibility_json();
    assert_eq!(
        field(node(&tree, "pair-code"), "name"),
        Some("Pairing code"),
        "{tree:#}"
    );
    assert!(find(&tree, "pair-too-long").is_none());
}

#[test]
fn a_payload_too_long_says_so() {
    let rt = runtime((), |(), _| {
        QrView::new("pair", "x".repeat(8000)).build(tokens())
    });
    assert!(find(&rt.accessibility_json(), "pair-too-long").is_some());
}
