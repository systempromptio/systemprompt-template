//! The messaging stream read as server-sent events: each blank-line ended
//! block becomes one (event, data) pair, comments (the keep-alive) are
//! skipped, and a line longer than the stream allows ends it.

use std::collections::VecDeque;
use std::time::{Duration, Instant};

use super::error::MembersError;

const LINE_LIMIT: usize = 64 * 1024;
const DEFAULT_EVENT: &str = "message";

#[derive(Debug, Default)]
pub struct SseParser {
    line: Vec<u8>,
    event: String,
    data: Vec<String>,
}

impl SseParser {
    pub fn feed(&mut self, bytes: &[u8]) -> Result<Vec<(String, String)>, MembersError> {
        let mut out = Vec::new();
        for &byte in bytes {
            if byte == b'\n' {
                let line = std::mem::take(&mut self.line);
                self.ended(&line, &mut out);
            } else if self.line.len() >= LINE_LIMIT {
                return Err(MembersError::Protocol(
                    "a stream line is longer than this app reads".to_owned(),
                ));
            } else {
                self.line.push(byte);
            }
        }
        Ok(out)
    }

    fn ended(&mut self, raw: &[u8], out: &mut Vec<(String, String)>) {
        let raw = raw.strip_suffix(b"\r").unwrap_or(raw);
        let line = String::from_utf8_lossy(raw);
        if line.is_empty() {
            if !self.data.is_empty() || !self.event.is_empty() {
                let event = std::mem::take(&mut self.event);
                let event = if event.is_empty() {
                    DEFAULT_EVENT.to_owned()
                } else {
                    event
                };
                out.push((event, self.data.join("\n")));
                self.data.clear();
            }
            return;
        }
        if line.starts_with(':') {
            return;
        }
        let (field, value) = line
            .split_once(':')
            .map_or((&*line, ""), |(f, v)| (f, v.strip_prefix(' ').unwrap_or(v)));
        match field {
            "event" => value.clone_into(&mut self.event),
            "data" => self.data.push(value.to_owned()),
            _ => {},
        }
    }
}

#[derive(Debug)]
pub struct EventStream {
    response: reqwest::Response,
    parser: SseParser,
    pending: VecDeque<(String, String)>,
    heard: Instant,
}

impl EventStream {
    #[must_use]
    pub fn new(response: reqwest::Response) -> Self {
        Self {
            response,
            parser: SseParser::default(),
            pending: VecDeque::new(),
            heard: Instant::now(),
        }
    }

    pub async fn next(&mut self) -> Result<Option<(String, String)>, MembersError> {
        loop {
            if let Some(frame) = self.pending.pop_front() {
                return Ok(Some(frame));
            }
            let chunk = self
                .response
                .chunk()
                .await
                .map_err(|e| MembersError::Unreachable(e.without_url().to_string()))?;
            let Some(chunk) = chunk else {
                return Ok(None);
            };
            self.heard = Instant::now();
            self.pending.extend(self.parser.feed(&chunk)?);
        }
    }

    #[must_use]
    pub fn idle(&self) -> Duration {
        self.heard.elapsed()
    }
}
