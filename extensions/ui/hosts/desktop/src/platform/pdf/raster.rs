//! The PDF rasteriser over pdfium: open, measure, render and read a document.

use std::fmt;
use std::sync::OnceLock;

use pdfium_render::prelude::{
    PdfDocument, PdfPageIndex, PdfRenderConfig, Pdfium, PdfiumError, PdfiumInternalError, Pixels,
};

use super::zoom::raster_size;

// Why: pdfium's library state is per process (FPDF_InitLibrary on bind,
// FPDF_DestroyLibrary on drop), and every open document borrows it for its
// whole life, so it is bound once and never dropped.
static LIBRARY: OnceLock<Option<Pdfium>> = OnceLock::new();

/// Whether this process could load the pdfium library.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PdfCapability {
    Available,
    Missing,
}

/// Why a PDF could not be opened, rendered or read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PdfFault {
    Unavailable,
    Malformed,
    Locked,
    Unsupported,
    NoSuchPage { page: u32, count: u32 },
    Engine,
}

impl From<PdfiumError> for PdfFault {
    fn from(error: PdfiumError) -> Self {
        match error {
            PdfiumError::PdfiumLibraryInternalError(
                PdfiumInternalError::FileError | PdfiumInternalError::FormatError,
            ) => Self::Malformed,
            PdfiumError::PdfiumLibraryInternalError(PdfiumInternalError::PasswordError) => {
                Self::Locked
            },
            PdfiumError::PdfiumLibraryInternalError(PdfiumInternalError::SecurityError) => {
                Self::Unsupported
            },
            _ => Self::Engine,
        }
    }
}

/// A page's width and height in PDF points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PageSize {
    pub width: f64,
    pub height: f64,
}

/// A rendered page: RGBA pixels, row by row from the top.
#[derive(Clone, PartialEq, Eq)]
pub struct PageRaster {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

impl fmt::Debug for PageRaster {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("PageRaster")
            .field("width", &self.width)
            .field("height", &self.height)
            .field("bytes", &self.rgba.len())
            .finish()
    }
}

fn bind() -> Option<Pdfium> {
    let beside = std::env::current_exe().ok().and_then(|exe| {
        exe.parent()
            .map(Pdfium::pdfium_platform_library_name_at_path)
    });
    let bindings = beside
        .and_then(|path| Pdfium::bind_to_library(path).ok())
        .or_else(|| Pdfium::bind_to_system_library().ok())?;
    Some(Pdfium::new(bindings))
}

fn library() -> Result<&'static Pdfium, PdfFault> {
    LIBRARY
        .get_or_init(bind)
        .as_ref()
        .ok_or(PdfFault::Unavailable)
}

pub fn capability() -> PdfCapability {
    if library().is_ok() {
        PdfCapability::Available
    } else {
        PdfCapability::Missing
    }
}

/// An open PDF and the size of each of its pages.
pub struct PdfFile {
    document: PdfDocument<'static>,
    sizes: Vec<PageSize>,
}

impl fmt::Debug for PdfFile {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("PdfFile")
            .field("sizes", &self.sizes)
            .finish_non_exhaustive()
    }
}

impl PdfFile {
    pub fn open(bytes: Vec<u8>) -> Result<Self, PdfFault> {
        let document = library()?.load_pdf_from_byte_vec(bytes, None)?;
        let sizes = document
            .pages()
            .page_sizes()?
            .iter()
            .map(|rect| PageSize {
                width: f64::from(rect.width().value),
                height: f64::from(rect.height().value),
            })
            .collect();
        Ok(Self { document, sizes })
    }

    pub fn page_count(&self) -> u32 {
        u32::try_from(self.sizes.len()).unwrap_or(u32::MAX)
    }

    pub fn page_sizes(&self) -> &[PageSize] {
        &self.sizes
    }

    fn index(&self, page: u32) -> Result<(PdfPageIndex, PageSize), PdfFault> {
        let missing = PdfFault::NoSuchPage {
            page,
            count: self.page_count(),
        };
        let slot = page.checked_sub(1).ok_or(missing)?;
        let size = usize::try_from(slot)
            .ok()
            .and_then(|at| self.sizes.get(at))
            .copied()
            .ok_or(missing)?;
        let index = PdfPageIndex::try_from(slot).ok().ok_or(missing)?;
        Ok((index, size))
    }

    pub fn render(&self, page: u32, scale: f64, pixel_ratio: f64) -> Result<PageRaster, PdfFault> {
        let (index, size) = self.index(page)?;
        let (width, height) = raster_size(size.width, size.height, scale, pixel_ratio);
        let target = |side: u32| Pixels::try_from(side.max(1)).ok().ok_or(PdfFault::Engine);
        let config = PdfRenderConfig::new().set_target_size(target(width)?, target(height)?);
        let pages = self.document.pages();
        let shown = pages.get(index)?;
        let bitmap = shown.render_with_config(&config)?;
        let pixels = |length: Pixels| u32::try_from(length).ok().ok_or(PdfFault::Engine);
        Ok(PageRaster {
            width: pixels(bitmap.width())?,
            height: pixels(bitmap.height())?,
            rgba: bitmap.as_rgba_bytes(),
        })
    }

    pub fn text(&self, page: u32) -> Result<String, PdfFault> {
        let (index, _) = self.index(page)?;
        let pages = self.document.pages();
        let page = pages.get(index)?;
        let text = page.text()?.all();
        Ok(text)
    }
}
