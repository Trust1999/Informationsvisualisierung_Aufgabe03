use crate::tree_render::TreeRenderer;
use std::path::Path;

mod modified_walker_algorithmus;
mod node;
mod tree_render;
mod walker_algorithmus;

fn main() {
    let graph_path = Path::new("./Daten/BJL-Tree-1.graphml");

    let mut graph_walker = walker_algorithmus::WalkerAlgorithmus::new_from_file(graph_path.into())
        .expect("Error creating graph");

    let root_id = "root";

    if graph_walker.POSITIONETREE(root_id) {
        for node in &graph_walker.nodes {
            println!(
                "Node {}: X = {}, Y = {}, PRELIM = {}, MODIFIER = {}",
                node.my_node.id, node.XCOORD, node.YCOORD, node.PRELIM, node.MODIFIER
            );
        }

        println!("Walker Algorithmus erfolgreich beendet");

        // Baum zeichnen und als PNG speichern
        let renderer_default = TreeRenderer::default();

        renderer_default
            .save_png_auto(&graph_walker, "./Ausgabe/BJL-Tree-1.png")
            .expect("Fehler beim Zeichnen");

        let renderer_style = TreeRenderer::default().with_style(45, 30);

        renderer_style
            .save_png(&graph_walker, "./Ausgabe/BJL-Tree-2.png")
            .expect("Fehler beim Zeichnen");

        //println!("PNG-Größe: {} x {} Pixel", width, height);
    } else {
        println!("No root node found");
    }

    let mut graph_modified_walker =
        modified_walker_algorithmus::ModifiedWalkerAlgorithmus::new_from_file(graph_path.into())
            .expect("Error creating graph");

    if graph_modified_walker.POSITIONETREE(root_id) {
        for node in &graph_modified_walker.nodes {
            println!(
                "Node {}: X = {}, Y = {}, PRELIM = {}, MODIFIER = {}",
                node.my_node.id, node.XCOORD, node.YCOORD, node.PRELIM, node.MODIFIER
            );
        }

        println!("Walker Algorithmus erfolgreich beendet");

        // Baum zeichnen und als PNG speichern
        /*let renderer_default = TreeRenderer::default();

            renderer_default
                .save_png(
                    &graph_modified_walker,
                    "./Ausgabe/BJL-Tree-3.png"
                )
                .expect("Fehler beim Zeichnen");

            let renderer_style = TreeRenderer::default()
                .with_style(100, 30);

            let (width, height) = renderer_style
                .save_png_auto(
                    &graph_modified_walker,
                    "./Ausgabe/BJL-Tree-4.png"
                )
                .expect("Fehler beim Zeichnen");

            println!("PNG-Größe: {} x {} Pixel", width, height);
        } else {
            println!("No root node found");
        */
    }
}
