//! The PDF viewer (dynwork `views/drive/pdf.ts`).
//!
//! [`zoom`] holds the arithmetic: the pages drawn (those in view and one
//! either side) and the device pixel size a page is rasterised at, within a
//! pixel budget. [`raster`] opens a document over pdfium, measures its pages
//! and renders one to RGBA. [`pages`] keeps the open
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
