//! Module `gpui_shell::elements::elements_state`.
//!
//! Domain responsibility: per-frame declarative element tree hit-test state,
//! hovered/active element IDs, cursor shape resolution, and pointer-capture tracking.

use serde::{Deserialize, Serialize};

use crate::elements::elements_types::CursorShape;

/// Mutable interaction state derived from declarative UI elements per frame.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ElementsState {
    pub hovered_element_id: Option<u64>,
    pub pressed_element_id: Option<u64>,
    pub pointer_capture_id: Option<u64>,
    pub active_cursor: CursorShape,
    pub total_rendered_elements: usize,
}

impl ElementsState {
    /// Initializes an empty element interaction state.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Updates hovered element and resolves the active mouse cursor shape.
    pub fn set_hover(&mut self, element_id: Option<u64>, cursor: CursorShape) {
        self.hovered_element_id = element_id;
        self.active_cursor = if element_id.is_some() {
            cursor
        } else {
            CursorShape::Arrow
        };
    }

    /// Begins a pointer press on the currently hovered or explicit element ID.
    pub fn begin_press(&mut self, element_id: u64, capture_pointer: bool) {
        self.pressed_element_id = Some(element_id);
        if capture_pointer {
            self.pointer_capture_id = Some(element_id);
        }
    }

    /// Finishes pointer press and returns `true` when click completed on the same element.
    pub fn end_press(&mut self) -> bool {
        let clicked = matches!(
            (self.pressed_element_id, self.hovered_element_id),
            (Some(pressed), Some(hovered)) if pressed == hovered
        );
        self.pressed_element_id = None;
        self.pointer_capture_id = None;
        clicked
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn press_and_release_detects_same_element_click() {
        let mut st = ElementsState::new();
        st.set_hover(Some(7), CursorShape::PointingHand);
        st.begin_press(7, true);
        assert_eq!(st.pointer_capture_id, Some(7));
        assert!(st.end_press());
        assert_eq!(st.pointer_capture_id, None);
    }
}
