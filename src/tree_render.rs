use crate::walker_algorithmus::WalkerAlgorithmus;
use plotters::prelude::*;
use std::path::Path;

/// Einstellungen für die PNG-Ausgabe des Baums.
pub struct TreeRenderer {
    pub width: u32,
    pub height: u32,
    pub node_radius: i32,
    pub font_size: u32,
    pub horizontal_padding: f64,
    pub vertical_padding: f64,
}

impl Default for TreeRenderer {
    fn default() -> Self {
        Self {
            width: 1600,
            height: 1000,
            node_radius: 7,
            font_size: 16,
            horizontal_padding: 2.0,
            vertical_padding: 2.0,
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

    /// Zeichnet die von Walker berechneten X-/Y-Koordinaten und speichert den Baum als PNG.
    ///
    /// Die Kanten werden aus `MyNode.parent` rekonstruiert. Als Knotenbeschriftung
    /// wird die jeweilige GraphML-ID verwendet.
    pub fn save_png<P: AsRef<Path>>(
        &self,
        graph: &WalkerAlgorithmus,
        output_path: P,
    ) -> Result<(), String> {
        if graph.nodes.is_empty() {
            return Err("Der Baum enthält keine Knoten.".to_string());
        }

        if self.width == 0 || self.height == 0 {
            return Err("Bildbreite und Bildhöhe müssen größer als 0 sein.".to_string());
        }

        if graph
            .nodes
            .iter()
            .any(|n| !n.XCOORD.is_finite() || !n.YCOORD.is_finite())
        {
            return Err("Mindestens ein Knoten besitzt ungültige Koordinaten.".to_string());
        }

        let min_x = graph
            .nodes
            .iter()
            .map(|n| n.XCOORD)
            .fold(f64::INFINITY, f64::min);
        let max_x = graph
            .nodes
            .iter()
            .map(|n| n.XCOORD)
            .fold(f64::NEG_INFINITY, f64::max);
        let min_y = graph
            .nodes
            .iter()
            .map(|n| n.YCOORD)
            .fold(f64::INFINITY, f64::min);
        let max_y = graph
            .nodes
            .iter()
            .map(|n| n.YCOORD)
            .fold(f64::NEG_INFINITY, f64::max);

        let x_span = (max_x - min_x).max(1.0);
        let y_span = (max_y - min_y).max(1.0);
        let x_pad = x_span * self.horizontal_padding.max(0.0) / 2.0;
        let y_pad = y_span * self.vertical_padding.max(0.0) / 2.0;

        // Plotters zeichnet Y nach oben. Durch die Negation wird Level 0 oben dargestellt.
        let x_range = (min_x - x_pad)..(max_x + x_pad);
        let y_range = (-max_y - y_pad)..(-min_y + y_pad);

        let backend = BitMapBackend::new(output_path.as_ref(), (self.width, self.height));
        let root = backend.into_drawing_area();
        root.fill(&WHITE)
            .map_err(|e| format!("PNG-Hintergrund konnte nicht gezeichnet werden: {e}"))?;

        let mut chart = ChartBuilder::on(&root)
            .margin(25)
            .build_cartesian_2d(x_range, y_range)
            .map_err(|e| format!("Koordinatensystem konnte nicht erstellt werden: {e}"))?;

        chart
            .configure_mesh()
            .disable_mesh()
            .draw()
            .map_err(|e| format!("Koordinatensystem konnte nicht gezeichnet werden: {e}"))?;

        // Erst alle Kanten zeichnen, damit die Knoten anschließend darüber liegen.
        for node in &graph.nodes {
            if let Some(parent_id) = node.parent.as_deref() {
                let parent = graph
                    .nodes
                    .iter()
                    .find(|candidate| candidate.my_node.id == parent_id)
                    .ok_or_else(|| {
                        format!(
                            "Parent-Knoten '{parent_id}' von '{}' wurde nicht gefunden.",
                            node.my_node.id
                        )
                    })?;

                chart
                    .draw_series(std::iter::once(PathElement::new(
                        vec![(parent.XCOORD, -parent.YCOORD), (node.XCOORD, -node.YCOORD)],
                        BLACK.stroke_width(2),
                    )))
                    .map_err(|e| format!("Kante konnte nicht gezeichnet werden: {e}"))?;
            }
        }

        // Knoten und Beschriftungen zeichnen.
        for node in &graph.nodes {
            let point = (node.XCOORD, -node.YCOORD);

            chart
                .draw_series(std::iter::once(Circle::new(
                    point,
                    self.node_radius,
                    RGBColor(70, 130, 180).filled(),
                )))
                .map_err(|e| {
                    format!(
                        "Knoten '{}' konnte nicht gezeichnet werden: {e}",
                        node.my_node.id
                    )
                })?;

            chart
                .draw_series(std::iter::once(Text::new(
                    node.my_node.id.clone(),
                    point,
                    ("sans-serif", self.font_size).into_font().color(&BLACK),
                )))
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
