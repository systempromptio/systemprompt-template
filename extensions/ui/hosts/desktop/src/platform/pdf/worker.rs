//! The PDF render thread: jobs in, rasters out, the UI woken on each answer.

use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread::JoinHandle;

use super::pages::{PdfDone, PdfJob, PdfSource};
use super::raster::{PageRaster, PdfFault, PdfFile};

/// Something that renders one page of a PDF on the worker's thread.
pub trait Rasterise {
    fn render(&mut self, job: &PdfJob) -> Result<(u32, PageRaster), PdfFault>;
}

/// The rasteriser over pdfium, keeping the last document open.
#[derive(Debug, Default)]
pub struct PdfiumRaster {
    open: Option<(PdfSource, PdfFile)>,
}

impl Rasterise for PdfiumRaster {
    fn render(&mut self, job: &PdfJob) -> Result<(u32, PageRaster), PdfFault> {
        let reuse = self
            .open
            .as_ref()
            .is_some_and(|(source, _)| *source == job.key.source);
        if !reuse {
            self.open = None;
            let file = PdfFile::open(job.bytes.to_vec())?;
            self.open = Some((job.key.source.clone(), file));
        }
        let (_, file) = self.open.as_ref().ok_or(PdfFault::Engine)?;
        let raster = file.render(job.key.page, job.scale, job.pixel_ratio)?;
        Ok((file.page_count(), raster))
    }
}

/// The render thread and the two channels to it.
#[derive(Debug)]
pub struct PdfWorker {
    jobs: Option<Sender<PdfJob>>,
    done: Receiver<PdfDone>,
    thread: Option<JoinHandle<()>>,
}

impl PdfWorker {
    // Why: `make` runs on the worker's thread, so a rasteriser that is not
    // Send (pdfium's documents) never crosses threads.
    pub fn spawn<R, M, W>(make: M, wake: W) -> std::io::Result<Self>
    where
        R: Rasterise,
        M: FnOnce() -> R + Send + 'static,
        W: Fn() + Send + 'static,
    {
        let (jobs, inbox) = channel::<PdfJob>();
        let (answers, done) = channel();
        let thread = std::thread::Builder::new()
            .name("pdf-pages".to_owned())
            .spawn(move || {
                let mut raster = make();
                for job in inbox {
                    let result = raster.render(&job);
                    if answers
                        .send(PdfDone {
                            key: job.key,
                            result,
                        })
                        .is_err()
                    {
                        break;
                    }
                    wake();
                }
            })?;
        Ok(Self {
            jobs: Some(jobs),
            done,
            thread: Some(thread),
        })
    }

    // Why: false once the thread has gone, so the caller can say the pages are
    // unviewable.
    pub fn send(&self, jobs: Vec<PdfJob>) -> bool {
        let Some(sender) = self.jobs.as_ref() else {
            return false;
        };
        jobs.into_iter().all(|job| sender.send(job).is_ok())
    }

    pub fn drain(&self) -> Vec<PdfDone> {
        self.done.try_iter().collect()
    }
}

impl Drop for PdfWorker {
    fn drop(&mut self) {
        self.jobs = None;
        if let Some(thread) = self.thread.take() {
            // Why: discard-ok: a worker that panicked has nothing left to hand back.
            drop(thread.join());
        }
    }
}
