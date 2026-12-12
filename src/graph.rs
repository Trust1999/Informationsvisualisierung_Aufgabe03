use std::fs;
use std::mem::type_info::Bool;
use std::path::Path;
use graphml::{parse_graphml, Edge, Node};
use crate::Node::MyNode;

pub struct Graph{
    // Graph Information
    nodes: Vec<MyNode>,
    edges: Vec<Edge>,

    //  Global Variable
    LevelZeroPtr: Vec<Option<String>>,
    xTopAdjustment: usize,
    yTopAdjustment: usize,

    // Global Constant
    levelSeperation: usize,
    MaxDepth: usize,
    SiblingSeperation: usize,
    SubtreeSeperation: usize,
}

impl Graph{
    pub fn new_from_file(file_path: Box<Path>) -> Result<Graph, String> {
        let graph_str = fs::read_to_string(file_path)
            .expect("Should have been able to read the file");

        let (vec_node, vec_edge) = parse_graphml(&*graph_str).map_err(|err| err.to_string())?;

        Ok(Graph{
            nodes: vec_node.iter()
                .map(|node| MyNode::new(node, &vec_node, &vec_edge)).collect::<Vec<MyNode>>(),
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

    fn update_level_zero_ptr(
        &mut self,
        node: &MyNode,
    ) {
        if self.LevelZeroPtr.len() <=  node.depth{
            self.LevelZeroPtr.resize(node.depth + 1, None);
        }

        self.LevelZeroPtr[node.depth] = Some(node.my_node.id.clone());
    }

    pub fn POSITIONETREE(Node: MyNode) -> bool {
        true
    }

    pub fn FIRSTWALK(Node: MyNode, Level: usize) {

    }

    pub fn SECONDWALK(Node: MyNode, Level: usize, Modsum: usize) {

    }

    pub fn APPORTION(Node: MyNode, Level: usize) {

    }

    pub fn GETLEFTMOST(Node: MyNode, Level: usize, Depth: usize) -> String {

    }

    pub fn MEANNOESIZE(LeftNode: MyNode, RightNode: MyNode) -> f64 {

    }

    pub fn CHECKESTSRANGE(xValue: f64, yValue:f64) -> bool {

    }

    pub fn INITPREVNODELISZT() {

    }

    pub fn GETPREVNODELEVEL(Level: usize) -> String {

    }

    pub fn STEPREVNODEATLEVEL (Level: usize, Node: MyNode) {

    }


}