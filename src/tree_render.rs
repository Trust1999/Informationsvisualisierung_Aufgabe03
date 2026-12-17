use std::collections::HashMap;
use std::path::Path;

use plotters::prelude::*;
use plotters::style::text_anchor::{HPos, Pos, VPos};

use crate::modified_walker_algorithmus::ModifiedWalkerAlgorithmus;
use crate::node::MyNode;
use crate::walker_algorithmus::WalkerAlgorithmus;

/// Gemeinsame Schnittstelle für Algorithmen, deren Ergebnis Baumkoordinaten enthält.
pub trait TreeGraph {
    fn tree_nodes(&self) -> &[MyNode];
    fn sibling_separation(&self) -> f64;
    fn level_separation(&self) -> f64;
}

impl TreeGraph for WalkerAlgorithmus {
    fn tree_nodes(&self) -> &[MyNode] {
        &self.nodes
    }

    fn sibling_separation(&self) -> f64 {
        self.get_SiblingSeperation()
    }

    fn level_separation(&self) -> f64 {
        self.get_LevelSeperation()
    }
}

impl TreeGraph for ModifiedWalkerAlgorithmus {
    fn tree_nodes(&self) -> &[MyNode] {
        &self.nodes
    }

    fn sibling_separation(&self) -> f64 {
        self.get_SiblingSeperation()
    }

    fn level_separation(&self) -> f64 {
        self.get_LevelSeperation()
    }
}

/// Zeichnet einen mit Walker positionierten Baum als PNG.
/// Die X- und Y-Achsen werden unabhängig auf die verfügbare Bildfläche skaliert,
/// damit der Baum nicht als kleines Quadrat in der Mitte des Bildes erscheint.
#[derive(Clone, Copy)]
pub struct TreeRenderer {
    pub width: u32,
    pub height: u32,
    pub node_radius: i32,
    pub font_size: u32,
    pub left_margin: i32,
    pub right_margin: i32,
    pub top_margin: i32,
    pub bottom_margin: i32,
    pub label_offset: i32,
}

impl Default for TreeRenderer {
    fn default() -> Self {
        Self {
            width: 2400,
            height: 1400,
            node_radius: 8,
            font_size: 22,
            left_margin: 90,
            right_margin: 230,
            top_margin: 110,
            bottom_margin: 90,
            label_offset: 6,
        }
    }
}

impl TreeRenderer {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            ..Self::default()
        }
    }

    /// Leitet Knotenradius und Schriftgröße aus der Dichte des Baums sowie
    /// `SiblingSeperation` ab, damit Knoten und Beschriftungen gut zueinander passen.
    fn adaptive_style(&self, graph: &impl TreeGraph) -> (i32, u32) {
        let pixels_per_unit = 40.0_f64;
        let sibling_sep = graph.sibling_separation().max(0.1);
        let sibling_sep_px = sibling_sep * pixels_per_unit;

        let mut min_same_level_gap = f64::INFINITY;
        for (i, a) in graph.tree_nodes().iter().enumerate() {
            for b in graph.tree_nodes().iter().skip(i + 1) {
                if a.depth == b.depth {
                    let gap = (a.XCOORD - b.XCOORD).abs();
                    if gap > 1e-9 {
                        min_same_level_gap = min_same_level_gap.min(gap);
                    }
                }
            }
        }

        // Referenzabstand kombiniert den tatsächlichen kleinsten horizontalen Abstand
        // auf derselben Ebene mit dem konfigurierten SiblingSeperation-Wert.
        let effective_gap_px = if min_same_level_gap.is_finite() {
            (min_same_level_gap * pixels_per_unit).max(sibling_sep_px * 0.6)
        } else {
            sibling_sep_px
        };

        let font_size = (self.font_size as f64)
            .min((effective_gap_px * 0.42).floor())
            .max(14.0) as u32;

        // Radius orientiert sich an SiblingSeperation und Schriftgröße, bleibt aber
        // auf einen sinnvollen Bereich begrenzt, damit der Kreis das Label nicht dominiert.
        let radius_from_sibling_sep = sibling_sep_px * 0.22;
        let radius_from_gap = effective_gap_px * 0.24;
        let radius_from_font = font_size as f64 * 0.65;

        let radius = (self.node_radius.max(12) as f64)
            .max(radius_from_sibling_sep)
            .min(radius_from_font.max(radius_from_gap))
            .min(40.0)
            .round()
            .max(12.0) as i32;

        (radius, font_size)
    }

    fn estimate_right_margin(
        &self,
        graph: &impl TreeGraph,
        node_radius: i32,
        font_size: u32,
    ) -> i32 {
        let max_chars = graph
            .tree_nodes()
            .iter()
            .map(|n| n.my_node.id.chars().count())
            .max()
            .unwrap_or(1) as f64;

        // Zentrierter Text ragt rechts etwa zur Hälfte seiner Breite über den Knoten hinaus.
        let half_label_width = (max_chars * font_size as f64 * 0.65) * 0.5;
        let needed_right = half_label_width + node_radius as f64 + 24.0;

        (self.right_margin as f64).max(needed_right).ceil() as i32
    }

    /// Optional: Schriftgröße und Knotengröße explizit setzen.
    pub fn with_style(mut self, node_radius: i32, font_size: u32) -> Self {
        self.node_radius = node_radius.max(1);
        self.font_size = font_size.max(1);
        self
    }

    /// Berechnet eine passende PNG-Größe aus den endgültigen Walker-Koordinaten.
    pub fn optimal_dimensions(&self, graph: &impl TreeGraph) -> Result<(u32, u32), String> {
        if graph.tree_nodes().is_empty() {
            return Err("Der Baum enthält keine Knoten.".to_string());
        }
        if graph
            .tree_nodes()
            .iter()
            .any(|n| !n.XCOORD.is_finite() || !n.YCOORD.is_finite())
        {
            return Err("Mindestens ein Knoten besitzt ungültige Koordinaten.".to_string());
        }

        let pixels_per_unit = 40.0_f64;
        let min_x = graph
            .tree_nodes()
            .iter()
            .map(|n| n.XCOORD)
            .fold(f64::INFINITY, f64::min);
        let max_x = graph
            .tree_nodes()
            .iter()
            .map(|n| n.XCOORD)
            .fold(f64::NEG_INFINITY, f64::max);
        let min_y = graph
            .tree_nodes()
            .iter()
            .map(|n| n.YCOORD)
            .fold(f64::INFINITY, f64::min);
        let max_y = graph
            .tree_nodes()
            .iter()
            .map(|n| n.YCOORD)
            .fold(f64::NEG_INFINITY, f64::max);

        let x_span = (max_x - min_x).max(1.0);
        let y_span = (max_y - min_y).max(graph.level_separation().max(1.0));

        let (node_radius, font_size) = self.adaptive_style(graph);
        let right_margin = self.estimate_right_margin(graph, node_radius, font_size);
        let top_margin = self
            .top_margin
            .max(font_size as i32 + node_radius + self.label_offset.max(0) + 24);

        let width =
            (x_span * pixels_per_unit + self.left_margin.max(0) as f64 + right_margin as f64)
                .ceil()
                .max(1200.0) as u32;

        let height =
            (y_span * pixels_per_unit + top_margin as f64 + self.bottom_margin.max(0) as f64)
                .ceil()
                .max(800.0) as u32;

        Ok((width, height))
    }

    /// Berechnet automatisch Radius, Schriftgröße und Bildgröße (inkl. `SiblingSeperation`)
    /// und speichert den Baum als PNG.
    pub fn save_png_auto<P: AsRef<Path>>(
        &self,
        graph: &impl TreeGraph,
        output_path: P,
    ) -> Result<(u32, u32), String> {
        let (node_radius, font_size) = self.adaptive_style(graph);
        let right_margin = self.estimate_right_margin(graph, node_radius, font_size);
        let top_margin = self
            .top_margin
            .max(font_size as i32 + node_radius + self.label_offset.max(0) + 24);

        let styled_self = Self {
            node_radius,
            font_size,
            right_margin,
            top_margin,
            ..*self
        };

        let (width, height) = styled_self.optimal_dimensions(graph)?;
        let renderer = Self {
            width,
            height,
            ..styled_self
        };

        renderer.save_png(graph, output_path)?;
        Ok((width, height))
    }

    /// Zeichnet die Walker-Koordinaten und speichert das Ergebnis als PNG.
    pub fn save_png<P: AsRef<Path>>(
        &self,
        graph: &impl TreeGraph,
        output_path: P,
    ) -> Result<(), String> {
        if graph.tree_nodes().is_empty() {
            return Err("Der Baum enthält keine Knoten.".to_string());
        }
        if self.width == 0 || self.height == 0 {
            return Err("Bildbreite und Bildhöhe müssen größer als 0 sein.".to_string());
        }
        if graph
            .tree_nodes()
            .iter()
            .any(|n| !n.XCOORD.is_finite() || !n.YCOORD.is_finite())
        {
            return Err("Mindestens ein Knoten besitzt ungültige Koordinaten.".to_string());
        }

        let min_x = graph
            .tree_nodes()
            .iter()
            .map(|n| n.XCOORD)
            .fold(f64::INFINITY, f64::min);
        let max_x = graph
            .tree_nodes()
            .iter()
            .map(|n| n.XCOORD)
            .fold(f64::NEG_INFINITY, f64::max);
        let min_y = graph
            .tree_nodes()
            .iter()
            .map(|n| n.YCOORD)
            .fold(f64::INFINITY, f64::min);
        let max_y = graph
            .tree_nodes()
            .iter()
            .map(|n| n.YCOORD)
            .fold(f64::NEG_INFINITY, f64::max);

        let plot_left = self.left_margin;
        let plot_right = self.width as i32 - self.right_margin;
        let plot_top = self.top_margin;
        let plot_bottom = self.height as i32 - self.bottom_margin;
        if plot_right <= plot_left || plot_bottom <= plot_top {
            return Err("Die Ränder sind für die gewählte Bildgröße zu groß.".to_string());
        }

        let x_span = (max_x - min_x).max(1.0);
        let y_span = (max_y - min_y).max(1.0);
        let plot_width = (plot_right - plot_left) as f64;
        let plot_height = (plot_bottom - plot_top) as f64;

        let to_pixel = |x: f64, y: f64| -> (i32, i32) {
            let px = plot_left as f64 + ((x - min_x) / x_span) * plot_width;
            let py = plot_top as f64 + ((y - min_y) / y_span) * plot_height;
            (px.round() as i32, py.round() as i32)
        };

        let backend = BitMapBackend::new(output_path.as_ref(), (self.width, self.height));
        let root = backend.into_drawing_area();
        root.fill(&WHITE)
            .map_err(|e| format!("Hintergrund konnte nicht gezeichnet werden: {e}"))?;

        let mut positions: HashMap<&str, (i32, i32)> =
            HashMap::with_capacity(graph.tree_nodes().len());
        for node in graph.tree_nodes() {
            positions.insert(node.my_node.id.as_str(), to_pixel(node.XCOORD, node.YCOORD));
        }

        // 1. Kanten zuerst zeichnen
        for node in graph.tree_nodes() {
            if let Some(parent_id) = node.parent.as_deref() {
                let parent_pos = *positions.get(parent_id).ok_or_else(|| {
                    format!(
                        "Parent-Knoten '{parent_id}' von '{}' wurde nicht gefunden.",
                        node.my_node.id
                    )
                })?;
                let child_pos = positions[node.my_node.id.as_str()];
                root.draw(&PathElement::new(
                    vec![parent_pos, child_pos],
                    BLACK.stroke_width(3),
                ))
                .map_err(|e| {
                    format!(
                        "Kante zu '{}' konnte nicht gezeichnet werden: {e}",
                        node.my_node.id
                    )
                })?;
            }
        }

        // 2. Knotenkreise zeichnen
        for node in graph.tree_nodes() {
            let (x, y) = positions[node.my_node.id.as_str()];
            root.draw(&Circle::new(
                (x, y),
                self.node_radius,
                RGBColor(70, 130, 180).filled(),
            ))
            .map_err(|e| {
                format!(
                    "Knoten '{}' konnte nicht gezeichnet werden: {e}",
                    node.my_node.id
                )
            })?;
        }

        // 3. Beschriftungen zuletzt und klar oberhalb des Kreises zeichnen
        let label_style = TextStyle::from(("sans-serif", self.font_size).into_font())
            .color(&BLACK)
            .pos(Pos::new(HPos::Center, VPos::Bottom));

        for node in graph.tree_nodes() {
            let (x, y) = positions[node.my_node.id.as_str()];
            let label_y = y - self.node_radius - self.label_offset.max(2);
            root.draw(&Text::new(
                node.my_node.id.clone(),
                (x, label_y),
                label_style.clone(),
            ))
            .map_err(|e| {
                format!(
                    "Beschriftung '{}' konnte nicht gezeichnet werden: {e}",
                    node.my_node.id
                )
            })?;
        }

        root.present()
            .map_err(|e| format!("PNG-Datei konnte nicht gespeichert werden: {e}"))?;
        Ok(())
    }
}
