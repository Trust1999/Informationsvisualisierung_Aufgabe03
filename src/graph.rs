use std::fs;
use std::path::Path;
use graphml::{parse_graphml, Edge, Node};

#[derive(Debug)]
pub struct Graph{
    // Graph Information
    nodes: Vec<Node>,
    edges: Vec<Edge>,

    //  Global Variable
    LevelZeroPtr: Vec<*mut Node>,
    xTopAdjustment: usize,
    yTopAdjustment: usize,

    // Global Constant
    levelSeperation: usize,
    MaxDepth: usize,
    SiblingSeperation: usize,
    SubtreeSeperation: usize,
}

impl Graph{
    pub fn new_from_file(file_path: Box<Path>) -> Result<self::Graph, String> {
        let graph_str = fs::read_to_string(file_path)
            .expect("Should have been able to read the file");

        let (vec_node, vec_edge) = parse_graphml(&*graph_str).map_err(|err| err.to_string())?;

        Ok(Graph{
            nodes: vec_node,
            edges: vec_edge,
            LevelZeroPtr: Vec::new(),
            xTopAdjustment: 0,
            yTopAdjustment: 0,
            levelSeperation: 0,
            MaxDepth: 0,
            SiblingSeperation: 0,
            SubtreeSeperation: 0,
        })
    }

    // Der Parent des Aktuellen Node
    pub fn Parent(node: Node){

    }

    // Das leftmost Node des Aktuellen Node
    pub fn FIRSTCHILD(node: Node){

    }

    // Das nähste Linke Geschwisterchen des Aktuellen Node
    pub fn LEFTSIBLING(node: Node){

    }

    // Das nähste Rechte Geschwisterchen des Aktuellen Node
    pub fn RIGHTSIBLING(node: Node){

    }

    // Die aktuelle x-Kordinate des Aktuellen Knotens
    pub fn XCOORD(node: Node){

    }

    // Die aktuelle y-Kordinate des Aktuellen Knotens
    pub fn YCOORD(node: Node){

    }

    // Die vorläufige x-Kordinate des Aktuellen Knotens
    pub fn PRELIM(node: Node){

    }

    // Der Modifier Wert des Aktuellen Knotens
    pub fn MODIFIER(node: Node){

    }

    // Der Nächste linke Nachbar der Aktuellen Knotens
    pub fn LEFTNEIGBORST(node: Node){

    }
}