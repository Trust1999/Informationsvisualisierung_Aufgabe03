use std::path::Path;
use crate::tree_render::TreeRenderer;

mod node;
mod walkerAlgorithmus;
mod tree_render;

fn main() {
    let graph_path = Path::new("./Daten/BJL-Tree-1.graphml");

    let mut graph = walkerAlgorithmus::WalkerAlgorithmus::new_from_file(
        graph_path.into()
    ).expect("Error creating graph");

    let root_id = "root";

    if graph.POSITIONETREE(root_id) {
        for node in &graph.nodes {
            println!(
                "Node {}: X = {}, Y = {}, PRELIM = {}, MODIFIER = {}",
                node.my_node.id,
                node.XCOORD,
                node.YCOORD,
                node.PRELIM,
                node.MODIFIER
            );
        }

        println!("Walker Algorithmus erfolgreich beendet");

        // Baum zeichnen und als PNG speichern
        let renderer = TreeRenderer::default();

        renderer.save_png(
            &graph,
            "./Ausgabe/BJL-Tree-1.png"
        ).expect("Fehler beim Zeichnen des Baums");

        println!("Baum wurde als PNG gespeichert.");

    } else {
        println!("No root node found");
    }
}
