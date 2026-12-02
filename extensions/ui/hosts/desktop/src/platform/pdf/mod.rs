//! The PDF viewer (dynwork `views/drive/pdf.ts`).
//!
//! [`zoom`] holds the arithmetic: zoom levels and fit-width, the pages drawn
//! (those in view and one either side) and the device pixel size a page is
//! rasterised at. [`raster`] opens a document over pdfium, measures its pages,
//! renders one to RGBA and reads its text. [`pages`] keeps the open
//! document's pages by document, revision and page, and [`worker`] renders
//! them off the UI thread.

pub mod pages;
pub mod raster;
pub mod worker;
pub mod zoom;

#[cfg(test)]
mod pages_tests;
#[cfg(test)]
mod raster_tests;
#[cfg(test)]
mod tests;
