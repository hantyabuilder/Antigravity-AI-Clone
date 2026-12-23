//! Module `gpui_shell::elements::elements_types`.
//!
//! Domain responsibility: retained UI primitive roles (Div, Text, Svg, ScrollView,
//! TextInput), interaction cursor hints, hit-test layers, and accessible labels.

use serde::{Deserialize, Serialize};

use crate::error::{GpuiShellError, Result};

/// Primitive element kind emitted by GPUI declarative views.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ElementKind {
    Container,
    TextRun,
    IconSvg,
    ScrollRegion,
    CodeViewport,
    TextInput,
    SplitterHandle,
}

/// Mouse cursor glyph hint shown while hovering over an element.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CursorShape {
    #[default]
    Arrow,
    IBeam,
    PointingHand,
    ResizeHorizontal,
    ResizeVertical,
    NotAllowed,
}

/// Pointer/scroll hit-testing participation policy for a rendered element node.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HitTestBehavior {
    #[default]
    Opaque,
    Translucent,
    PassThrough,
}

/// Accessible role and metadata exported by UI elements for keyboard & AT navigation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ElementAccessibilityMeta {
    pub element_id: String,
    pub role: String,
    pub label: Option<String>,
    pub disabled: bool,
    pub tab_index: Option<i32>,
}

/// Retained element node summary queued across prepaint and paint phases.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ElementDescriptor {
    pub node_id: u64,
    pub kind: ElementKind,
    pub cursor: CursorShape,
    pub hit_test: HitTestBehavior,
    pub z_index: i32,
    pub clip_overflow: bool,
    pub accessibility: Option<ElementAccessibilityMeta>,
}

impl ElementDescriptor {
    /// Constructs a container element descriptor with sensible defaults.
    #[must_use]
    pub const fn container(node_id: u64) -> Self {
        Self {
            node_id,
            kind: ElementKind::Container,
            cursor: CursorShape::Arrow,
            hit_test: HitTestBehavior::Opaque,
            z_index: 0,
            clip_overflow: false,
            accessibility: None,
        }
    }

    /// Validates non-zero node ID and accessibility identifiers when present.
    pub fn validate(&self) -> Result<()> {
        if self.node_id == 0 {
            return Err(GpuiShellError::InvalidState(
                "element descriptor node_id must be >= 1".to_owned(),
            ));
        }
        if let Some(a11y) = &self.accessibility {
            if a11y.element_id.trim().is_empty() || a11y.role.trim().is_empty() {
                return Err(GpuiShellError::InvalidState(
                    "element accessibility id and role cannot be empty".to_owned(),
                ));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_element_descriptors_and_accessibility_meta() -> Result<()> {
        let mut el = ElementDescriptor::container(42);
        el.cursor = CursorShape::PointingHand;
        el.accessibility = Some(ElementAccessibilityMeta {
            element_id: "btn-run".to_owned(),
            role: "button".to_owned(),
            label: Some("Run workspace tests".to_owned()),
            disabled: false,
            tab_index: Some(0),
        });
        el.validate()?;

        let zero = ElementDescriptor::container(0);
        assert!(zero.validate().is_err());
        Ok(())
    }
}
