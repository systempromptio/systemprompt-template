//! A server-sent events decoder: bytes in, `(id, data)` frames out.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

/// One event of a stream: its `id:` and its joined `data:` lines.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatSseFrame {
    pub id: Option<String>,
    pub data: String,
}

/// Collects bytes until a blank line ends an event; comments (heartbeats) are
/// skipped.
#[derive(Debug, Default)]
pub struct ChatSseDecoder {
    pending: Vec<u8>,
    id: Option<String>,
    data: Vec<String>,
}

impl ChatSseDecoder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&mut self, bytes: &[u8]) -> Vec<ChatSseFrame> {
        self.pending.extend_from_slice(bytes);
        let mut frames = Vec::new();
        while let Some(end) = self.pending.iter().position(|byte| *byte == b'\n') {
            let line: Vec<u8> = self.pending.drain(..=end).collect();
            let line = String::from_utf8_lossy(&line);
            let line = line.trim_end_matches(['\n', '\r']);
            if let Some(frame) = self.line(line) {
                frames.push(frame);
            }
        }
        frames
    }

    fn line(&mut self, line: &str) -> Option<ChatSseFrame> {
        if line.is_empty() {
            if self.data.is_empty() {
                return None;
            }
            return Some(ChatSseFrame {
                id: self.id.take(),
                data: std::mem::take(&mut self.data).join("\n"),
            });
        }
        if line.starts_with(':') {
            return None;
        }
        let (field, value) = line.split_once(':').unwrap_or((line, ""));
        let value = value.strip_prefix(' ').unwrap_or(value);
        match field {
            "data" => self.data.push(value.to_owned()),
            "id" => self.id = Some(value.to_owned()),
            _ => {},
        }
        None
    }
}
