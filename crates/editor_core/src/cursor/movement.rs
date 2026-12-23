//! Module `editor_core::cursor::movement`.
//!
//! Domain responsibility: Unicode-safe cursor navigation primitives including
//! smart-home indentation toggling, identifier-aware word jumps, vertical
//! movement with sticky preferred column, and document bounds clamping.

use serde::{Deserialize, Serialize};

/// Zero-based cursor location paired with sticky column memory for vertical motion.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct CaretPos {
    pub line: usize,
    pub col_char: usize,
    pub preferred_col: usize,
}

/// High-level editor navigation motion.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CursorMotion {
    Left,
    Right,
    WordLeft,
    WordRight,
    LineStartSmart,
    LineStartHard,
    LineEnd,
    Up,
    Down,
    DocumentStart,
    DocumentEnd,
}

/// Computes the next [`CaretPos`] inside `lines` (without trailing newlines).
#[must_use]
pub fn apply_motion(pos: CaretPos, motion: CursorMotion, lines: &[&str]) -> CaretPos {
    if lines.is_empty() {
        return CaretPos::default();
    }
    let last_line = lines.len().saturating_sub(1);
    let line = pos.line.min(last_line);
    let cur_len = char_len(lines[line]);
    let col = pos.col_char.min(cur_len);

    match motion {
        CursorMotion::Left => {
            if col > 0 {
                let next_col = col - 1;
                CaretPos {
                    line,
                    col_char: next_col,
                    preferred_col: next_col,
                }
            } else if line > 0 {
                let prev_len = char_len(lines[line - 1]);
                CaretPos {
                    line: line - 1,
                    col_char: prev_len,
                    preferred_col: prev_len,
                }
            } else {
                CaretPos {
                    line: 0,
                    col_char: 0,
                    preferred_col: 0,
                }
            }
        }
        CursorMotion::Right => {
            if col < cur_len {
                let next_col = col + 1;
                CaretPos {
                    line,
                    col_char: next_col,
                    preferred_col: next_col,
                }
            } else if line < last_line {
                CaretPos {
                    line: line + 1,
                    col_char: 0,
                    preferred_col: 0,
                }
            } else {
                CaretPos {
                    line,
                    col_char: cur_len,
                    preferred_col: cur_len,
                }
            }
        }
        CursorMotion::WordLeft => {
            let next_col = prev_word_boundary(lines[line], col);
            if next_col < col || line == 0 {
                CaretPos {
                    line,
                    col_char: next_col,
                    preferred_col: next_col,
                }
            } else {
                let prev_len = char_len(lines[line - 1]);
                CaretPos {
                    line: line - 1,
                    col_char: prev_len,
                    preferred_col: prev_len,
                }
            }
        }
        CursorMotion::WordRight => {
            let next_col = next_word_boundary(lines[line], col);
            if next_col > col || line == last_line {
                CaretPos {
                    line,
                    col_char: next_col,
                    preferred_col: next_col,
                }
            } else {
                CaretPos {
                    line: line + 1,
                    col_char: 0,
                    preferred_col: 0,
                }
            }
        }
        CursorMotion::LineStartSmart => {
            let indent = leading_whitespace_chars(lines[line]);
            let target = if col == indent { 0 } else { indent };
            CaretPos {
                line,
                col_char: target,
                preferred_col: target,
            }
        }
        CursorMotion::LineStartHard => CaretPos {
            line,
            col_char: 0,
            preferred_col: 0,
        },
        CursorMotion::LineEnd => CaretPos {
            line,
            col_char: cur_len,
            preferred_col: cur_len,
        },
        CursorMotion::Up => {
            if line == 0 {
                CaretPos {
                    line: 0,
                    col_char: 0,
                    preferred_col: pos.preferred_col,
                }
            } else {
                let target_line = line - 1;
                let target_col = pos.preferred_col.min(char_len(lines[target_line]));
                CaretPos {
                    line: target_line,
                    col_char: target_col,
                    preferred_col: pos.preferred_col,
                }
            }
        }
        CursorMotion::Down => {
            if line == last_line {
                CaretPos {
                    line: last_line,
                    col_char: cur_len,
                    preferred_col: pos.preferred_col,
                }
            } else {
                let target_line = line + 1;
                let target_col = pos.preferred_col.min(char_len(lines[target_line]));
                CaretPos {
                    line: target_line,
                    col_char: target_col,
                    preferred_col: pos.preferred_col,
                }
            }
        }
        CursorMotion::DocumentStart => CaretPos::default(),
        CursorMotion::DocumentEnd => {
            let end_col = char_len(lines[last_line]);
            CaretPos {
                line: last_line,
                col_char: end_col,
                preferred_col: end_col,
            }
        }
    }
}

fn char_len(line: &str) -> usize {
    line.chars().count()
}

fn leading_whitespace_chars(line: &str) -> usize {
    line.chars().take_while(|c| c.is_whitespace()).count()
}

fn char_class(ch: char) -> u8 {
    if ch.is_whitespace() {
        0
    } else if ch.is_alphanumeric() || ch == '_' {
        1
    } else {
        2
    }
}

fn prev_word_boundary(line: &str, col_char: usize) -> usize {
    let chars: Vec<char> = line.chars().collect();
    let mut i = col_char.min(chars.len());
    while i > 0 && char_class(chars[i - 1]) == 0 {
        i -= 1;
    }
    if i == 0 {
        return 0;
    }
    let kind = char_class(chars[i - 1]);
    while i > 0 && char_class(chars[i - 1]) == kind {
        i -= 1;
    }
    i
}

fn next_word_boundary(line: &str, col_char: usize) -> usize {
    let chars: Vec<char> = line.chars().collect();
    let mut i = col_char.min(chars.len());
    if i >= chars.len() {
        return chars.len();
    }
    let kind = char_class(chars[i]);
    if kind != 0 {
        while i < chars.len() && char_class(chars[i]) == kind {
            i += 1;
        }
    }
    while i < chars.len() && char_class(chars[i]) == 0 {
        i += 1;
    }
    i
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sticky_column_and_smart_home_behave_properly() {
        let lines = vec!["    let long_name = 42;", "x", "    return long_name;"];
        let start = CaretPos {
            line: 0,
            col_char: 12,
            preferred_col: 12,
        };
        let d1 = apply_motion(start, CursorMotion::Down, &lines);
        assert_eq!((d1.line, d1.col_char, d1.preferred_col), (1, 1, 12));
        let d2 = apply_motion(d1, CursorMotion::Down, &lines);
        assert_eq!((d2.line, d2.col_char, d2.preferred_col), (2, 12, 12));

        let home1 = apply_motion(d2, CursorMotion::LineStartSmart, &lines);
        assert_eq!(home1.col_char, 4);
        let home2 = apply_motion(home1, CursorMotion::LineStartSmart, &lines);
        assert_eq!(home2.col_char, 0);
    }

    #[test]
    fn word_jumps_respect_identifier_boundaries() {
        let lines = vec!["foo_bar(baz)"];
        let p = CaretPos::default();
        let w1 = apply_motion(p, CursorMotion::WordRight, &lines);
        assert_eq!(w1.col_char, 7); // stops at '('
        let w2 = apply_motion(w1, CursorMotion::WordRight, &lines);
        assert_eq!(w2.col_char, 8); // stops at 'b'
        let back = apply_motion(w2, CursorMotion::WordLeft, &lines);
        assert_eq!(back.col_char, 7);
    }
}
