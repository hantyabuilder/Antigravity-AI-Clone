//! Incremental `tree-sitter` edit construction converting byte splices into [`InputEdit`] descriptors.

use tree_sitter::{InputEdit, Point};

use crate::error::{EditorCoreError, Result};

/// Computes the 0-based `tree_sitter::Point { row, column }` (byte column) for `byte_offset`.
pub fn byte_to_point(text: &str, byte_offset: usize) -> Result<Point> {
    if byte_offset > text.len() || !text.is_char_boundary(byte_offset) {
        return Err(EditorCoreError::InvalidState(format!(
            "byte offset {byte_offset} is out of bounds or not a UTF-8 char boundary (len {})",
            text.len()
        )));
    }
    let prefix = &text[..byte_offset];
    let mut row = 0usize;
    let mut last_newline = 0usize;
    let mut saw_newline = false;
    for (idx, b) in prefix.bytes().enumerate() {
        if b == b'\n' {
            row = row.saturating_add(1);
            last_newline = idx.saturating_add(1);
            saw_newline = true;
        }
    }
    let column = if saw_newline {
        byte_offset.saturating_sub(last_newline)
    } else {
        byte_offset
    };
    Ok(Point { row, column })
}

/// Advances `start` by traversing `inserted_text`, returning the resulting `Point`.
#[must_use]
pub fn advance_point(start: Point, inserted_text: &str) -> Point {
    let mut row = start.row;
    let mut column = start.column;
    for b in inserted_text.bytes() {
        if b == b'\n' {
            row = row.saturating_add(1);
            column = 0;
        } else {
            column = column.saturating_add(1);
        }
    }
    Point { row, column }
}

/// Builds a validated [`InputEdit`] describing replacement of `[start_byte, start_byte + removed_len)`
/// in `before` with `inserted_text`.
pub fn build_input_edit(
    before: &str,
    start_byte: usize,
    removed_len: usize,
    inserted_text: &str,
) -> Result<InputEdit> {
    let old_end_byte = start_byte.checked_add(removed_len).ok_or_else(|| {
        EditorCoreError::InvalidState("edit byte range overflowed usize".to_owned())
    })?;
    let start_position = byte_to_point(before, start_byte)?;
    let old_end_position = byte_to_point(before, old_end_byte)?;
    let new_end_byte = start_byte.checked_add(inserted_text.len()).ok_or_else(|| {
        EditorCoreError::InvalidState("inserted edit byte length overflowed usize".to_owned())
    })?;
    let new_end_position = advance_point(start_position, inserted_text);

    Ok(InputEdit {
        start_byte,
        old_end_byte,
        new_end_byte,
        start_position,
        old_end_position,
        new_end_position,
    })
}

/// Computes the byte delta `(new_end_byte - old_end_byte)` represented by an [`InputEdit`].
#[must_use]
pub fn edit_byte_delta(edit: &InputEdit) -> isize {
    let new_end = isize::try_from(edit.new_end_byte).unwrap_or(isize::MAX);
    let old_end = isize::try_from(edit.old_end_byte).unwrap_or(isize::MAX);
    new_end.saturating_sub(old_end)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_multiline_input_edit_accurately() -> Result<()> {
        let before = "fn main() {\n    let x = 1;\n}\n";
        let start = before
            .find("let x = 1;")
            .ok_or_else(|| EditorCoreError::NotFound("needle missing".to_owned()))?;
        let inserted = "let x = 1;\n    let y = 2;";
        let edit = build_input_edit(before, start, "let x = 1;".len(), inserted)?;

        assert_eq!(edit.start_position, Point { row: 1, column: 4 });
        assert_eq!(edit.old_end_position, Point { row: 1, column: 14 });
        assert_eq!(edit.new_end_position, Point { row: 2, column: 14 });
        assert_eq!(edit_byte_delta(&edit), 15);
        Ok(())
    }

    #[test]
    fn rejects_mid_utf8_byte_offset() {
        let text = "héllo";
        assert!(byte_to_point(text, 2).is_err());
    }
}
