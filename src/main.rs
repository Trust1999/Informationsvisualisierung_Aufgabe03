use std::fs;
use std::path::Path;
use graphml::parse_graphml;
use crate::graph::Graph;

mod graph;
mod Node;

fn main() {
    let graph_path = Path::new("./Daten/BJL-Tree-1.graphml");

    let graph = Graph::new_from_file(graph_path.into()).expect("Error creating graph");

}
