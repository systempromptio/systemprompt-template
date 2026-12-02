//! The rasteriser over a PDF written in the test; without pdfium, its typed
//! absence.

#[path = "../../../tests/fixtures/tiny_pdf.rs"]
mod tiny_pdf;

use super::raster::{PageSize, PdfCapability, PdfFault, PdfFile, capability};
use tiny_pdf::{FixturePage, tiny_pdf};

fn fixture() -> Vec<u8> {
    tiny_pdf(&[
        FixturePage {
            width: 200,
            height: 100,
            text: "Hello",
        },
        FixturePage {
            width: 100,
            height: 300,
            text: "World",
        },
    ])
}

#[test]
fn the_fixture_is_a_pdf_with_its_cross_reference() {
    let bytes = String::from_utf8(fixture()).unwrap_or_default();
    assert!(bytes.starts_with("%PDF-1.4"));
    assert!(bytes.contains("/Count 2"));
    assert!(bytes.trim_end().ends_with("%%EOF"));
}

#[test]
fn without_pdfium_opening_says_so_rather_than_panicking() {
    if capability() == PdfCapability::Missing {
        assert_eq!(PdfFile::open(fixture()).err(), Some(PdfFault::Unavailable));
    }
}

#[test]
fn a_document_opens_measures_renders_and_reads() {
    if capability() == PdfCapability::Missing {
        return;
    }
    let opened = PdfFile::open(fixture());
    assert!(opened.is_ok(), "the fixture opens");
    let Ok(file) = opened else { return };
    assert_eq!(file.page_count(), 2);
    assert_eq!(
        file.page_sizes()[1],
        PageSize {
            width: 100.0,
            height: 300.0
        }
    );
    let rendered = file.render(1, 1.5, 2.0);
    assert!(rendered.is_ok(), "the first page renders");
    let Ok(raster) = rendered else { return };
    assert_eq!((raster.width, raster.height), (600, 300));
    assert_eq!(raster.rgba.len(), 600 * 300 * 4);
    assert_eq!(
        file.text(2).map(|text| text.trim().to_owned()),
        Ok("World".to_owned())
    );
    assert_eq!(
        file.text(3).err(),
        Some(PdfFault::NoSuchPage { page: 3, count: 2 })
    );
    assert_eq!(
        file.render(0, 1.0, 1.0).err(),
        Some(PdfFault::NoSuchPage { page: 0, count: 2 })
    );
}

#[test]
fn bytes_that_are_not_a_pdf_are_malformed() {
    if capability() == PdfCapability::Missing {
        return;
    }
    assert_eq!(
        PdfFile::open(b"not a pdf".to_vec()).err(),
        Some(PdfFault::Malformed)
    );
}
