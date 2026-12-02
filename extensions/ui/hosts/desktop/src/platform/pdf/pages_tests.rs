//! The open PDF's pages over a fake rasteriser, then over pdfium when this
//! process can load it.

use std::time::{Duration, Instant};

use super::pages::{PdfDone, PdfJob, PdfPages, PdfShown, PdfSource};
use super::raster::{PageRaster, PdfCapability, PdfFault, capability};
use super::worker::{PdfWorker, PdfiumRaster, Rasterise};

const PAGES: u32 = 3;

// Why: the raster tests own the shared fixture module; this is a two page
// PDF written out by hand, its cross reference left for pdfium to rebuild.
fn two_pages() -> Vec<u8> {
    let objects = [
        "<< /Type /Catalog /Pages 2 0 R >>",
        "<< /Type /Pages /Kids [3 0 R 4 0 R] /Count 2 >>",
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 100] >>",
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 100 300] >>",
    ];
    let mut pdf = String::from("%PDF-1.4\n");
    for (n, body) in objects.iter().enumerate() {
        pdf.push_str(&(n + 1).to_string());
        pdf.push_str(" 0 obj\n");
        pdf.push_str(body);
        pdf.push_str("\nendobj\n");
    }
    pdf.push_str("trailer\n<< /Root 1 0 R /Size 5 >>\n%%EOF\n");
    pdf.into_bytes()
}

fn source(revision: &str) -> PdfSource {
    PdfSource {
        document: "doc".to_owned(),
        revision: revision.to_owned(),
    }
}

struct Fake;

impl Rasterise for Fake {
    fn render(&mut self, job: &PdfJob) -> Result<(u32, PageRaster), PdfFault> {
        if job.bytes.is_empty() {
            return Err(PdfFault::Malformed);
        }
        Ok((
            PAGES,
            PageRaster {
                width: job.key.page,
                height: 1,
                rgba: vec![0; job.key.page as usize * 4],
            },
        ))
    }
}

fn answer(jobs: &[PdfJob]) -> Vec<PdfDone> {
    jobs.iter()
        .map(|job| PdfDone {
            key: job.key.clone(),
            result: Fake.render(job),
        })
        .collect()
}

fn settle(pages: &mut PdfPages, mut jobs: Vec<PdfJob>) -> usize {
    let mut rendered = 0;
    while !jobs.is_empty() {
        rendered += jobs.len();
        let done = answer(&jobs);
        jobs = done.into_iter().flat_map(|d| pages.rendered(d)).collect();
    }
    rendered
}

fn pages_of(jobs: &[PdfJob]) -> Vec<u32> {
    jobs.iter().map(|j| j.key.page).collect()
}

#[test]
fn a_new_source_asks_for_its_bytes_and_the_first_page() {
    let mut pages = PdfPages::default();
    assert!(pages.open(source("r1")));
    assert!(!pages.open(source("r1")));
    assert!(matches!(pages.shown(), PdfShown::Fetching));
    let jobs = pages.fetched(&source("r1"), vec![1]);
    assert_eq!(pages_of(&jobs), vec![1]);
    assert!(matches!(pages.shown(), PdfShown::Rendering { page: 1, .. }));
    let next = pages.rendered(answer(&jobs).remove(0));
    assert_eq!(pages_of(&next), vec![2]);
    assert!(matches!(
        pages.shown(),
        PdfShown::Page {
            page: 1,
            count: PAGES,
            ..
        }
    ));
}

#[test]
fn stepping_stays_in_the_document_and_reuses_what_is_kept() {
    let mut pages = PdfPages::default();
    pages.open(source("r1"));
    let first = pages.fetched(&source("r1"), vec![1]);
    assert_eq!(settle(&mut pages, first), 2);
    assert_eq!(pages_of(&pages.next_page()), vec![3]);
    assert!(matches!(pages.shown(), PdfShown::Page { page: 2, .. }));
    let more = pages.next_page();
    assert!(more.is_empty(), "page 3 is already asked for");
    assert!(pages.next_page().is_empty());
    assert!(matches!(pages.shown(), PdfShown::Rendering { page: 3, .. }));
    assert!(pages.previous_page().is_empty());
    assert!(pages.go_to(0).is_empty());
    assert!(matches!(pages.shown(), PdfShown::Page { page: 1, .. }));
}

#[test]
fn the_cache_is_keyed_by_revision_and_survives_a_switch_back() {
    let mut pages = PdfPages::default();
    pages.open(source("r1"));
    let jobs = pages.fetched(&source("r1"), vec![1]);
    settle(&mut pages, jobs);
    assert!(pages.open(source("r2")));
    let fresh = pages.fetched(&source("r2"), vec![1]);
    assert_eq!(pages_of(&fresh), vec![1], "a new revision renders again");
    let stale = PdfDone {
        key: super::pages::PdfPageKey {
            source: source("r1"),
            page: 1,
        },
        result: Err(PdfFault::Engine),
    };
    assert!(pages.rendered(stale).is_empty());
    assert!(pages.open(source("r1")));
    assert!(pages.fetched(&source("r1"), vec![1]).is_empty());
    assert!(matches!(
        pages.shown(),
        PdfShown::Rendering { page: 1, .. } | PdfShown::Page { .. }
    ));
}

#[test]
fn a_failed_page_or_fetch_says_so_and_a_zoom_renders_again() {
    let mut pages = PdfPages::default();
    pages.open(source("r1"));
    pages.fetch_failed(&source("other"), PdfFault::Engine);
    assert!(matches!(pages.shown(), PdfShown::Fetching));
    let jobs = pages.fetched(&source("r1"), Vec::new());
    settle(&mut pages, jobs);
    assert!(matches!(
        pages.shown(),
        PdfShown::Failed(PdfFault::Malformed)
    ));
    let mut zoomed = PdfPages::default();
    zoomed.open(source("r1"));
    let jobs = zoomed.fetched(&source("r1"), vec![1]);
    settle(&mut zoomed, jobs);
    assert!(zoomed.set_scale(1.0, 1.0).is_empty());
    assert_eq!(pages_of(&zoomed.set_scale(2.0, 1.0)), vec![1, 2]);
}

fn wait(worker: &PdfWorker, wanted: usize) -> Vec<PdfDone> {
    let start = Instant::now();
    let mut done = Vec::new();
    while done.len() < wanted && start.elapsed() < Duration::from_secs(20) {
        done.extend(worker.drain());
        std::thread::sleep(Duration::from_millis(5));
    }
    done
}

#[test]
fn the_worker_renders_off_the_ui_thread() {
    let worker = PdfWorker::spawn(|| Fake, || {});
    let Ok(worker) = worker else {
        panic!("the worker starts");
    };
    let mut pages = PdfPages::default();
    pages.open(source("r1"));
    assert!(worker.send(pages.fetched(&source("r1"), vec![1])));
    let done = wait(&worker, 1);
    assert_eq!(done.len(), 1);
    for d in done {
        pages.rendered(d);
    }
    assert!(matches!(pages.shown(), PdfShown::Page { page: 1, .. }));
}

#[test]
fn pdfium_renders_a_real_page_when_it_is_present() {
    // Why: a run that points the loader at a pdfium build says so, and then
    // a missing library is a failure rather than a skip.
    if std::env::var_os("PDFIUM_EXPECTED").is_some() {
        assert_eq!(capability(), PdfCapability::Available);
    }
    if capability() == PdfCapability::Missing {
        return;
    }
    let bytes = two_pages();
    let Ok(worker) = PdfWorker::spawn(PdfiumRaster::default, || {}) else {
        panic!("the worker starts");
    };
    let mut pages = PdfPages::default();
    pages.open(source("r1"));
    assert!(worker.send(pages.fetched(&source("r1"), bytes)));
    let mut answered = wait(&worker, 1);
    let first = answered.remove(0);
    assert!(
        matches!(&first.result, Ok((2, raster)) if raster.width == 200 && raster.height == 100)
    );
    assert!(worker.send(pages.rendered(first)));
    for d in wait(&worker, 1) {
        pages.rendered(d);
    }
    pages.next_page();
    assert!(matches!(
        pages.shown(),
        PdfShown::Page {
            page: 2,
            count: 2,
            ..
        }
    ));
}
