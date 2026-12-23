//! Set-of-Mark (SoM) visual bounding-box annotator for browser QA agents.

use std::fmt::Write as _;

use serde::{Deserialize, Serialize};

/// Pixel bounding box describing an interactive DOM element on the viewport.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ElementBounds {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl ElementBounds {
    /// Returns true if the element has visible area.
    #[must_use]
    pub fn is_visible(&self) -> bool {
        self.width >= 4.0 && self.height >= 4.0
    }

    /// Computes the center point `(cx, cy)` used for synthetic mouse clicks.
    #[must_use]
    pub fn center(&self) -> (f32, f32) {
        (self.x + self.width * 0.5, self.y + self.height * 0.5)
    }
}

/// Interactive DOM/AX node extracted before annotation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InteractiveElement {
    pub node_id: String,
    pub role: String,
    pub name: String,
    pub bounds: ElementBounds,
    pub visible: bool,
    pub disabled: bool,
}

/// Numbered visual mark bound to an interactive element center coordinate.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SomMark {
    pub mark_id: u32,
    pub node_id: String,
    pub role: String,
    pub name: String,
    pub bounds: ElementBounds,
    pub click_x: f32,
    pub click_y: f32,
}

/// Complete annotation bundle pairing SVG visual tags with a compact prompt table.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SomAnnotation {
    pub marks: Vec<SomMark>,
    pub overlay_svg: String,
    pub legend_text: String,
}

/// Annotator filtering interactive nodes into deterministic numbered marks.
#[derive(Debug, Clone, Copy)]
pub struct SomAnnotatorEngine {
    max_marks: usize,
    viewport_width: f32,
    viewport_height: f32,
}

impl SomAnnotatorEngine {
    /// Creates an annotator bounded to a viewport and maximum mark count.
    #[must_use]
    pub fn new(viewport_width: f32, viewport_height: f32, max_marks: usize) -> Self {
        Self {
            max_marks: max_marks.max(1),
            viewport_width: viewport_width.max(1.0),
            viewport_height: viewport_height.max(1.0),
        }
    }

    /// Assigns deterministic `[1..N]` marks and emits both an SVG overlay and text legend.
    #[must_use]
    pub fn annotate(&self, elements: &[InteractiveElement]) -> SomAnnotation {
        let mut marks = Vec::new();
        for el in elements {
            if marks.len() >= self.max_marks {
                break;
            }
            if !el.visible || el.disabled || !el.bounds.is_visible() {
                continue;
            }
            if !self.intersects_viewport(el.bounds) {
                continue;
            }
            let (click_x, click_y) = el.bounds.center();
            let mark_id = (marks.len() + 1) as u32;
            marks.push(SomMark {
                mark_id,
                node_id: el.node_id.clone(),
                role: el.role.clone(),
                name: el.name.clone(),
                bounds: el.bounds,
                click_x,
                click_y,
            });
        }

        let overlay_svg = self.render_overlay_svg(&marks);
        let legend_text = render_legend(&marks);
        SomAnnotation {
            marks,
            overlay_svg,
            legend_text,
        }
    }

    fn intersects_viewport(&self, b: ElementBounds) -> bool {
        b.x < self.viewport_width
            && b.y < self.viewport_height
            && (b.x + b.width) > 0.0
            && (b.y + b.height) > 0.0
    }

    fn render_overlay_svg(&self, marks: &[SomMark]) -> String {
        let mut svg = String::new();
        let _ = writeln!(
            svg,
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"{}\" viewBox=\"0 0 {} {}\">",
            self.viewport_width, self.viewport_height, self.viewport_width, self.viewport_height
        );
        for mark in marks {
            let label_y = (mark.bounds.y - 16.0).max(2.0);
            let _ = writeln!(
                svg,
                "  <rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" fill=\"none\" stroke=\"#ea580c\" stroke-width=\"2\"/>",
                mark.bounds.x, mark.bounds.y, mark.bounds.width, mark.bounds.height
            );
            let _ = writeln!(
                svg,
                "  <rect x=\"{:.1}\" y=\"{:.1}\" width=\"24\" height=\"16\" rx=\"3\" fill=\"#ea580c\"/>",
                mark.bounds.x, label_y
            );
            let _ = writeln!(
                svg,
                "  <text x=\"{:.1}\" y=\"{:.1}\" font-family=\"monospace\" font-size=\"11\" fill=\"#ffffff\" text-anchor=\"middle\">{}</text>",
                mark.bounds.x + 12.0,
                label_y + 12.0,
                mark.mark_id
            );
        }
        svg.push_str("</svg>\n");
        svg
    }
}

fn render_legend(marks: &[SomMark]) -> String {
    let mut out = String::new();
    for mark in marks {
        let label = mark.name.trim();
        let _ = writeln!(
            out,
            "[{}] {} \"{}\" @ ({:.0}, {:.0})",
            mark.mark_id, mark.role, label, mark.click_x, mark.click_y
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skips_hidden_or_disabled_nodes_and_renders_svg_marks() {
        let annotator = SomAnnotatorEngine::new(1440.0, 900.0, 50);
        let result = annotator.annotate(&[
            InteractiveElement {
                node_id: "n1".to_owned(),
                role: "button".to_owned(),
                name: "Download".to_owned(),
                bounds: ElementBounds { x: 100.0, y: 20.0, width: 120.0, height: 36.0 },
                visible: true,
                disabled: false,
            },
            InteractiveElement {
                node_id: "n2".to_owned(),
                role: "button".to_owned(),
                name: "Hidden".to_owned(),
                bounds: ElementBounds { x: 10.0, y: 10.0, width: 50.0, height: 20.0 },
                visible: false,
                disabled: false,
            },
        ]);
        assert_eq!(result.marks.len(), 1);
        assert_eq!(result.marks[0].mark_id, 1);
        assert!(result.overlay_svg.contains("<svg"));
        assert!(result.legend_text.contains("[1] button \"Download\""));
    }
}
