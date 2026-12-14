use std::path::Path;

mod node;
mod walkerAlgorithmus;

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
    } else {
        println!("No root node found");
    }
}
