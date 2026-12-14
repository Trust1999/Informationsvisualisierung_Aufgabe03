use std::fs;
use crate::node::MyNode;
use graphml::{Edge, parse_graphml, Node};
use std::path::Path;

pub struct WalkerAlgorithmus {
    // Graph Information
    pub nodes: Vec<MyNode>,
    edges: Vec<Edge>,

    //  Global Variable
    LevelZeroPtr: Vec<Option<String>>,
    xTopAdjustment: f64,
    yTopAdjustment: f64,

    // Global Constant
    LevelSeperation: f64,
    MaxDepth: usize,
    SiblingSeperation: f64,
    SubtreeSeperation: f64,
}

impl WalkerAlgorithmus {
    pub fn new_from_file(file_path: Box<Path>) -> Result<WalkerAlgorithmus, String> {
        let graph_str =
            fs::read_to_string(file_path).expect("Should have been able to read the file");

        let (vec_node, vec_edge) = parse_graphml(&*graph_str).map_err(|err| err.to_string())?;

        Ok(WalkerAlgorithmus {
            nodes: vec_node
                .iter()
                .map(|node| MyNode::new(node, &vec_node, &vec_edge))
                .collect::<Vec<MyNode>>(),
            edges: vec_edge,
            LevelZeroPtr: Vec::new(),
            xTopAdjustment: 0.0,
            yTopAdjustment: 0.0,
            LevelSeperation: 5.0,
            MaxDepth: usize::MAX,
            SiblingSeperation: 5.0,
            SubtreeSeperation: 5.0,
        })
    }

    // Hilfsfunktionen
    fn get_index(&self, id: &str) -> Option<usize> {
        self.nodes
            .iter()
            .position(|node| node.my_node.id == id)
    }

    fn update_level_zero_ptr(&mut self, node: &MyNode) {
        if self.LevelZeroPtr.len() <= node.depth {
            self.LevelZeroPtr.resize(node.depth + 1, None);
        }

        self.LevelZeroPtr[node.depth] = Some(node.my_node.id.clone());
    }

    pub fn POSITIONETREE(&mut self, root_id: &str) -> bool {
        let Some(root) = self.get_index(root_id) else {
            return false;
        };

        self.INITPREVNODELISZT();

        self.FIRSTWALK(root, 0);

        self.SECONDWALK(root, 0, 0.0);

        true
    }

    fn FIRSTWALK(&mut self, Node: usize, Level: usize) {
        let Previous = self.GETPREVNODELEVEL(Level);

        self.nodes[Node].leftneigborst = Previous
            .map(|index| self.nodes[index].my_node.id.clone());

        self.STEPREVNODEATLEVEL(Level, Node);

        self.nodes[Node].MODIFIER = 0.0;

        if self.nodes[Node].firstchild.is_none() || Level == self.MaxDepth{
            if let Some(LeftSibling_id) = self.nodes[Node].leftsibling.clone() {
                let LeftSibling = self.get_index(&LeftSibling_id).unwrap();

                self.nodes[Node].PRELIM = self.nodes[LeftSibling].PRELIM
                    + self.SiblingSeperation
                    + self.MEANNODESIZE(LeftSibling, Node);
            }
            else {
                self.nodes[Node].PRELIM = 0.0;
            }
        }
        else {
            let Leftmost_id = self.nodes[Node].firstchild.clone().unwrap();
            let Leftmost = self.get_index(&Leftmost_id).unwrap();
            let mut Rightmost = Leftmost;

            self.FIRSTWALK(Node, Level + 1);

            while self.nodes[Rightmost].rightsibling.is_some(){
                let rightmost_id = self.nodes[Rightmost].firstchild.clone().unwrap();
                Rightmost = self.get_index(&rightmost_id).unwrap();

                self.FIRSTWALK(Rightmost, Level + 1);
            }

            let midpoint = (self.nodes[Leftmost].PRELIM + self.nodes[Rightmost].PRELIM)/2.0;

            if let Some(LeftSibling_id) = self.nodes[Leftmost].leftsibling.clone() {
                let left_sibling = self.get_index(&LeftSibling_id).unwrap();

                self.nodes[Node].PRELIM = self.nodes[left_sibling].PRELIM
                    + self.SiblingSeperation
                    + self.MEANNODESIZE(left_sibling, Node);
                self.nodes[Node].MODIFIER = self.nodes[Node].PRELIM - midpoint;
                self.APPORTION(Node, Level);
            }
            else {
                self.nodes[Node].PRELIM = midpoint;
            }
        }
    }

    pub fn SECONDWALK(&mut self, Node: usize, Level: usize, Modsum: f64) -> bool {
        let mut Result = false;

        if Level == self.MaxDepth{
            let xTemp = self.xTopAdjustment+ self.nodes[Node].PRELIM + Modsum;
            let yTemp = self.yTopAdjustment+ self.nodes[Node].PRELIM + Modsum;

            if self.CHECKESTSRANGE(xTemp, yTemp) {
                self.nodes[Node].XCOORD = xTemp;
                self.nodes[Node].YCOORD = yTemp;

                if let Some(Firstchild_id) = self.nodes[Node].firstchild.clone() {
                    let Firstchild = self.get_index(&Firstchild_id).unwrap();
                    Result = self.SECONDWALK(Firstchild, Level + 1, Modsum);
                }

                if Result && self.nodes[Node].rightsibling.is_some() {
                    let RightSibling_id = self.nodes[Node].rightsibling.clone().unwrap();
                    let RightSibling = self.get_index(&RightSibling_id).unwrap();

                    Result = self.SECONDWALK(RightSibling, Level + 1, Modsum);
                }
            }
            else {
                Result = false;
            }
        }
        else {
            Result = true;
        }
        Result
    }

    pub fn APPORTION(&mut self, Node: usize, Level: usize) {
        let Leftmost_id =  self.nodes[Node].firstchild.clone();
        let Neighbor_id = self.nodes[Node].leftneigborst.clone();
        let mut CompareDepth = 1;
        let DepthToStop = self.MaxDepth - Level;

        while Leftmost_id.is_some() && Neighbor_id.is_some() && CompareDepth <= DepthToStop {
            let mut Leftmost = self.get_index(&Leftmost_id.clone().unwrap()).unwrap();
            let Neighbor = self.get_index(&Neighbor_id.clone().unwrap()).unwrap();

            let mut LeftModesum = 0.0;
            let mut RightModesum = 0.0;

            let mut AncestorLeftmost = Leftmost.clone();
            let mut AncestorNeighbor = Neighbor.clone();

            for i in 0..DepthToStop{
                let AncestorLeftmost_id = self.nodes[AncestorLeftmost].parent.clone();
                AncestorLeftmost = self.get_index(&AncestorLeftmost_id.unwrap()).unwrap();

                let AncestorNeighbor_id = self.nodes[AncestorNeighbor].parent.clone();
                AncestorNeighbor = self.get_index(&AncestorNeighbor_id.unwrap()).unwrap();

                RightModesum = RightModesum + self.nodes[AncestorLeftmost].MODIFIER;
                LeftModesum = LeftModesum + self.nodes[AncestorNeighbor].MODIFIER;
            }

            let mut MoveDistance = self.nodes[Neighbor].PRELIM
                + LeftModesum
                + self.SiblingSeperation
                + self.MEANNODESIZE(Leftmost, Neighbor)
                - (self.nodes[Leftmost].PRELIM + RightModesum);

            if MoveDistance > 0.0 {
                let mut TempPtr = Some(Node);
                let mut LeftSiblings = 0;

                while let Some(current) = TempPtr {
                    if current == AncestorNeighbor {
                        break;
                    }

                    LeftSiblings += 1;
                    let Leftsibling_id = self.nodes[current].leftsibling.clone();
                    TempPtr = self.get_index(&Leftsibling_id.unwrap());
                }

                if TempPtr.is_some() {
                    let Portion = MoveDistance / LeftSiblings as f64;
                    TempPtr = Some(Node);
                    let mut TempPtr_Some = TempPtr.unwrap();

                    while TempPtr_Some == AncestorNeighbor {
                        self.nodes[TempPtr_Some].PRELIM = self.nodes[TempPtr_Some].PRELIM + MoveDistance;
                        self.nodes[TempPtr_Some].MODIFIER = self.nodes[TempPtr_Some].MODIFIER + MoveDistance;
                        MoveDistance = MoveDistance - Portion;
                        let LeftSibling_id = self.nodes[TempPtr_Some].leftsibling.clone();
                        match LeftSibling_id {
                            Some(l) => TempPtr_Some = self.get_index(&l).unwrap(),
                            None => break,
                        }
                    }
                }
                else {
                    return;
                }
            }
            CompareDepth += 1;

            if self.nodes[Leftmost].firstchild.is_none(){
                Leftmost = self.GETLEFTMOST(Node,0,CompareDepth).unwrap()
            }
            else{
                let firstchild_id = self.nodes[Leftmost].firstchild.clone().unwrap();
                Leftmost = self.get_index(&firstchild_id).unwrap();
            }
        }
    }

    pub fn GETLEFTMOST(&mut self, Node: usize, Level: usize, Depth: usize) -> Option<usize> {
        if Level >= Depth {
            Some(Node)
        }
        else if self.nodes[Node].firstchild.is_some(){
            None
        }
        else {
            let mut Rightmost_id = self.nodes[Node].firstchild.clone().unwrap();
            let mut Rightmost = self.get_index(&Rightmost_id).unwrap();

            let mut Leftmost = self.GETLEFTMOST(Rightmost, Level + 1, Depth);
            while Leftmost.is_some() && self.nodes[Rightmost].rightsibling.is_some(){
                Rightmost_id = self.nodes[Rightmost].rightsibling.clone().unwrap();
                Rightmost = self.get_index(&Rightmost_id).unwrap();

                Leftmost = self.GETLEFTMOST(Rightmost, Level + 1, Depth);
            }

            Leftmost
        }
    }

    pub fn MEANNODESIZE(&mut self, LeftNode: usize, RightNode: usize) -> f64 {
        // Alle Knoten haben momentan die gleiche Breite.
        // RIGHTSIZE(left) + LEFTSIZE(right)
        1.0
    }

    pub fn CHECKESTSRANGE(&mut self, xValue: f64, yValue: f64) -> bool {
        xValue.is_finite() && yValue.is_finite()
    }

    pub fn INITPREVNODELISZT(&mut self) {
        self.LevelZeroPtr =
            vec![None; self.nodes.len() + 1];
    }

    pub fn GETPREVNODELEVEL(&mut self, Level: usize) -> Option<usize> {
        self.LevelZeroPtr
            .get(Level)
            .and_then(|id| id.as_ref())
            .and_then(|id| self.get_index(id))
    }

    pub fn STEPREVNODEATLEVEL(&mut self, Level: usize, Node: usize) {
        if self.LevelZeroPtr.len() <= Level {
            self.LevelZeroPtr.resize(Level + 1, None);
        }

        self.LevelZeroPtr[Level] =
            Some(self.nodes[Node].my_node.id.clone());
    }
}
