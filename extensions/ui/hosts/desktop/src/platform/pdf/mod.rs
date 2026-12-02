//! The PDF viewer's arithmetic (dynwork `views/drive/pdf.ts`).
//!
//! Zoom levels
//! and fit-width, the pages drawn (those in view and one either side) and the
//! device pixel size a page is rasterised at. The rasteriser itself, over
//! pdfium, is not here yet: see the lane's open items.

pub mod zoom;

#[cfg(test)]
mod tests;
