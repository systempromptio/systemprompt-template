//! The open PDF's pages: fetched once, rendered off the UI thread by the
//! worker, kept by document, revision and page, and walked page by page.

use std::collections::BTreeSet;
use std::sync::Arc;

use systemprompt_ui_views::components::theme::rune::Pixels;

use super::raster::{PageRaster, PdfFault};
use super::zoom::pages_near;

// Why: the pages kept at once per window; the oldest goes first.
const KEPT: usize = 12;
// Why: the pages rendered either side of the one shown, so a step is instant.
const AROUND: u32 = 1;

/// One PDF as the Drive names it: its document and the revision read.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PdfSource {
    pub document: String,
    pub revision: String,
}

/// One page of one source.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PdfPageKey {
    pub source: PdfSource,
    pub page: u32,
}

/// A page the worker is asked to render, with the bytes it renders from.
#[derive(Clone, Debug)]
pub struct PdfJob {
    pub key: PdfPageKey,
    pub bytes: Arc<[u8]>,
    pub scale: f64,
    pub pixel_ratio: f64,
}

/// What the worker answered for one job: the page count and its raster.
#[derive(Debug)]
pub struct PdfDone {
    pub key: PdfPageKey,
    pub result: Result<(u32, PageRaster), PdfFault>,
}

/// What the open PDF shows now.
#[derive(Clone, Debug)]
pub enum PdfShown {
    Fetching,
    Rendering {
        page: u32,
        count: u32,
    },
    Page {
        page: u32,
        count: u32,
        image: Box<Pixels>,
    },
    Failed(PdfFault),
}

/// The open PDF's pages and the ones kept from before.
#[derive(Clone, Debug)]
pub struct PdfPages {
    source: Option<PdfSource>,
    bytes: Option<Arc<[u8]>>,
    count: Option<u32>,
    page: u32,
    scale: f64,
    pixel_ratio: f64,
    kept: Vec<(PdfPageKey, Pixels)>,
    asked: BTreeSet<PdfPageKey>,
    fault: Option<PdfFault>,
}

impl Default for PdfPages {
    fn default() -> Self {
        Self {
            source: None,
            bytes: None,
            count: None,
            page: 1,
            scale: 1.0,
            pixel_ratio: 1.0,
            kept: Vec::new(),
            asked: BTreeSet::new(),
            fault: None,
        }
    }
}

impl PdfPages {
    // Why: true when the source is new and its bytes must be fetched.
    pub fn open(&mut self, source: PdfSource) -> bool {
        if self.source.as_ref() == Some(&source) {
            return false;
        }
        self.source = Some(source);
        self.bytes = None;
        self.count = None;
        self.page = 1;
        self.asked.clear();
        self.fault = None;
        true
    }

    pub fn close(&mut self) {
        self.source = None;
        self.bytes = None;
        self.count = None;
        self.asked.clear();
        self.fault = None;
    }

    #[must_use]
    pub const fn source(&self) -> Option<&PdfSource> {
        self.source.as_ref()
    }

    pub fn fetched(&mut self, source: &PdfSource, bytes: Vec<u8>) -> Vec<PdfJob> {
        if self.source.as_ref() != Some(source) {
            return Vec::new();
        }
        self.bytes = Some(Arc::from(bytes));
        self.jobs()
    }

    pub fn fetch_failed(&mut self, source: &PdfSource, fault: PdfFault) {
        if self.source.as_ref() == Some(source) {
            self.fault = Some(fault);
        }
    }

    pub fn go_to(&mut self, page: u32) -> Vec<PdfJob> {
        let last = self.count.unwrap_or(1).max(1);
        self.page = page.clamp(1, last);
        self.jobs()
    }

    pub fn next_page(&mut self) -> Vec<PdfJob> {
        self.go_to(self.page.saturating_add(1))
    }

    pub fn previous_page(&mut self) -> Vec<PdfJob> {
        self.go_to(self.page.saturating_sub(1))
    }

    pub fn set_scale(&mut self, scale: f64, pixel_ratio: f64) -> Vec<PdfJob> {
        let same = (scale - self.scale).abs() < f64::EPSILON
            && (pixel_ratio - self.pixel_ratio).abs() < f64::EPSILON;
        if same {
            return Vec::new();
        }
        self.scale = scale;
        self.pixel_ratio = pixel_ratio;
        let source = self.source.clone();
        self.kept
            .retain(|(key, _)| Some(&key.source) != source.as_ref());
        self.asked.clear();
        self.jobs()
    }

    pub fn rendered(&mut self, done: PdfDone) -> Vec<PdfJob> {
        self.asked.remove(&done.key);
        if self.source.as_ref() != Some(&done.key.source) {
            return Vec::new();
        }
        match done.result {
            Ok((count, raster)) => {
                let first = self.count.is_none();
                self.count = Some(count);
                self.keep(done.key, &raster);
                if first { self.jobs() } else { Vec::new() }
            },
            Err(fault) => {
                if done.key.page == self.page {
                    self.fault = Some(fault);
                }
                Vec::new()
            },
        }
    }

    #[must_use]
    pub fn shown(&self) -> PdfShown {
        if let Some(fault) = self.fault {
            return PdfShown::Failed(fault);
        }
        let Some(source) = self.source.as_ref().filter(|_| self.bytes.is_some()) else {
            return PdfShown::Fetching;
        };
        let count = self.count.unwrap_or(self.page);
        let key = PdfPageKey {
            source: source.clone(),
            page: self.page,
        };
        self.kept.iter().find(|(k, _)| *k == key).map_or(
            PdfShown::Rendering {
                page: self.page,
                count,
            },
            |(_, image)| PdfShown::Page {
                page: self.page,
                count,
                image: Box::new(image.clone()),
            },
        )
    }

    fn keep(&mut self, key: PdfPageKey, raster: &PageRaster) {
        let image = Pixels::new();
        image.set(raster.width, raster.height, raster.rgba.clone());
        self.kept.retain(|(k, _)| *k != key);
        if self.kept.len() == KEPT {
            self.kept.remove(0);
        }
        self.kept.push((key, image));
    }

    fn jobs(&mut self) -> Vec<PdfJob> {
        let (Some(source), Some(bytes)) = (self.source.clone(), self.bytes.clone()) else {
            return Vec::new();
        };
        let pages = self.count.map_or_else(
            || vec![self.page],
            |count| pages_near(&[self.page], count, AROUND),
        );
        let mut jobs = Vec::new();
        for page in pages {
            let key = PdfPageKey {
                source: source.clone(),
                page,
            };
            if self.kept.iter().any(|(k, _)| *k == key) || !self.asked.insert(key.clone()) {
                continue;
            }
            jobs.push(PdfJob {
                key,
                bytes: Arc::clone(&bytes),
                scale: self.scale,
                pixel_ratio: self.pixel_ratio,
            });
        }
        jobs
    }
}
