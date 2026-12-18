use crate::tree_render::TreeRenderer;
use std::path::Path;

mod modified_walker_algorithmus;
mod node;
mod tree_render;
mod walker_algorithmus;

fn main() {
    let graph_path_vec = vec![
        Path::new("./Daten/BJL-Tree-1.graphml"),
        Path::new("./Daten/Tree-2-einfach.graphml"),
        Path::new("./Daten/Tree-3-klein.graphml"),
        Path::new("./Daten/Tree-4-mittel.graphml"),
        Path::new("./Daten/Tree-5-gross.graphml"),
        Path::new("./Daten/Tree-6-komplex.graphml"),
        Path::new("./Daten/Tree-7-Schneeflocke.graphml"),
        Path::new("./Daten/Tree-8-Koralle.graphml"),
        Path::new("./Daten/Tree-9-Unregelmaessig.graphml"),
    ];

    let mut i = 1;
    for (i, graph_path) in (1..).zip(graph_path_vec .into_iter()){
        let mut graph_walker =
            walker_algorithmus::WalkerAlgorithmus::new_from_file(graph_path.into())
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

            let path1 = format!("./Ausgabe/BJL-Tree-Walker-Auto-{}.png", i);
            let path2 = format!("./Ausgabe/BJL-Tree-Walker-Style-{}.png", i);
            renderer_default
                .save_png_auto(&graph_walker, path1)
                .expect("Fehler beim Zeichnen");

            let renderer_style = TreeRenderer::default().with_style(45, 30);

            renderer_style
                .save_png(&graph_walker, path2)
                .expect("Fehler beim Zeichnen");

            //println!("PNG-Größe: {} x {} Pixel", width, height);
        } else {
            println!("No root node found");
        }

        let mut graph_modified_walker =
            modified_walker_algorithmus::ModifiedWalkerAlgorithmus::new_from_file(
                graph_path.into(),
            )
            .expect("Error creating graph");

        graph_modified_walker.TREELAYOUT(root_id);
        for node in &graph_modified_walker.nodes {
            println!(
                "Node {}: X = {}, Y = {}, PRELIM = {}, MODIFIER = {}",
                node.my_node.id, node.XCOORD, node.YCOORD, node.PRELIM, node.MODIFIER
            );
        }

        println!("Modifizierter Walker Algorithmus erfolgreich beendet");

        let path3 = format!("./Ausgabe/BJL-Tree-Mod-Walker-Auto-{}.png", i);
        // Modifizierten Baum zeichnen und als PNG speichern
        let renderer_modified = TreeRenderer::default();

        let (width, height) = renderer_modified
            .save_png_auto(&graph_modified_walker, path3)
            .expect("Fehler beim Zeichnen des modifizierten Baums");

        println!(
            "Modifizierter Baum gespeichert ({} x {} Pixel)",
            width, height
        );
    }
}
