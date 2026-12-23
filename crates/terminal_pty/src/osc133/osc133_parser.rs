//! OSC 133 shell integration parser tracking command block boundaries and exit codes.

use serde::{Deserialize, Serialize};

/// Semantic shell integration marker emitted via `ESC ] 133 ; <code> ST`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Osc133Marker {
    /// `133;A` — prompt start.
    PromptStart,
    /// `133;B` — command input start (prompt end).
    CommandStart,
    /// `133;C` — command execution start (output start).
    OutputStart,
    /// `133;D[;exit_code]` — command execution finished.
    CommandFinished { exit_code: Option<i32> },
}

/// Completed or in-flight command block extracted from a terminal byte stream.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommandBlock {
    pub block_id: u64,
    pub command_line: String,
    pub output: String,
    pub exit_code: Option<i32>,
    pub completed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    Idle,
    CommandInput,
    CommandOutput,
}

/// Stateful stream parser isolating OSC 133 markers from visible terminal output.
#[derive(Debug, Default)]
pub struct Osc133Parser {
    pending: Vec<u8>,
    phase: Phase,
    next_block_id: u64,
    active_command: String,
    active_output: String,
    completed_blocks: Vec<CommandBlock>,
}

impl Default for Phase {
    fn default() -> Self {
        Self::Idle
    }
}

impl Osc133Parser {
    /// Creates a new OSC 133 stream tracker.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Feeds raw PTY output bytes, returning clean display text and newly parsed markers.
    pub fn feed(&mut self, bytes: &[u8]) -> (String, Vec<Osc133Marker>) {
        self.pending.extend_from_slice(bytes);
        let mut clean = String::new();
        let mut markers = Vec::new();
        let mut cursor = 0usize;

        while cursor < self.pending.len() {
            let slice = &self.pending[cursor..];
            if slice.starts_with(b"\x1b]133;") {
                let payload_start = cursor + 6;
                if let Some((payload_end, next_cursor)) = find_osc_terminator(&self.pending, payload_start) {
                    let payload = String::from_utf8_lossy(&self.pending[payload_start..payload_end]);
                    if let Some(marker) = parse_osc133_payload(&payload) {
                        self.apply_marker(marker);
                        markers.push(marker);
                    }
                    cursor = next_cursor;
                    continue;
                }
                // Wait for remaining terminator bytes on next chunk.
                break;
            }

            let next_esc = slice[1..]
                .iter()
                .position(|&b| b == 0x1b)
                .map_or(slice.len(), |pos| pos + 1);
            let text_chunk = String::from_utf8_lossy(&slice[..next_esc]);
            self.append_text(&text_chunk);
            clean.push_str(&text_chunk);
            cursor += next_esc;
        }

        if cursor > 0 {
            self.pending.drain(..cursor);
        }
        (clean, markers)
    }

    /// Returns all completed command blocks captured so far.
    #[must_use]
    pub fn completed_blocks(&self) -> &[CommandBlock] {
        &self.completed_blocks
    }

    /// Returns true while a command is actively executing between `133;C` and `133;D`.
    #[must_use]
    pub fn is_command_running(&self) -> bool {
        self.phase == Phase::CommandOutput
    }

    fn append_text(&mut self, text: &str) {
        match self.phase {
            Phase::Idle => {}
            Phase::CommandInput => self.active_command.push_str(text),
            Phase::CommandOutput => self.active_output.push_str(text),
        }
    }

    fn apply_marker(&mut self, marker: Osc133Marker) {
        match marker {
            Osc133Marker::PromptStart => {
                self.phase = Phase::Idle;
                self.active_command.clear();
                self.active_output.clear();
            }
            Osc133Marker::CommandStart => {
                self.phase = Phase::CommandInput;
                self.active_command.clear();
            }
            Osc133Marker::OutputStart => {
                self.phase = Phase::CommandOutput;
                self.active_output.clear();
            }
            Osc133Marker::CommandFinished { exit_code } => {
                let block_id = self.next_block_id;
                self.next_block_id = self.next_block_id.saturating_add(1);
                self.completed_blocks.push(CommandBlock {
                    block_id,
                    command_line: std::mem::take(&mut self.active_command).trim().to_owned(),
                    output: std::mem::take(&mut self.active_output),
                    exit_code,
                    completed: true,
                });
                self.phase = Phase::Idle;
            }
        }
    }
}

fn find_osc_terminator(bytes: &[u8], start: usize) -> Option<(usize, usize)> {
    let mut idx = start;
    while idx < bytes.len() {
        if bytes[idx] == 0x07 {
            return Some((idx, idx + 1));
        }
        if bytes[idx] == 0x1b && idx + 1 < bytes.len() && bytes[idx + 1] == b'\\' {
            return Some((idx, idx + 2));
        }
        idx += 1;
    }
    None
}

fn parse_osc133_payload(payload: &str) -> Option<Osc133Marker> {
    let mut parts = payload.split(';');
    let code = parts.next()?;
    match code {
        "A" => Some(Osc133Marker::PromptStart),
        "B" => Some(Osc133Marker::CommandStart),
        "C" => Some(Osc133Marker::OutputStart),
        "D" => {
            let exit_code = parts.next().and_then(|s| s.parse::<i32>().ok());
            Some(Osc133Marker::CommandFinished { exit_code })
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracks_full_command_block_and_exit_code() {
        let mut parser = Osc133Parser::new();
        let stream = b"\x1b]133;A\x07$ \x1b]133;B\x07cargo test\x1b]133;C\x07ok\n\x1b]133;D;0\x1b\\";
        let (clean, markers) = parser.feed(stream);
        assert_eq!(markers.len(), 4);
        assert_eq!(clean, "$ cargo testok\n");
        let blocks = parser.completed_blocks();
        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].command_line, "cargo test");
        assert_eq!(blocks[0].output, "ok\n");
        assert_eq!(blocks[0].exit_code, Some(0));
        assert!(!parser.is_command_running());
    }
}
