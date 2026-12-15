use crate::node::MyNode;
use graphml::parse_graphml;
use std::fs;
use std::path::Path;

#[allow(non_snake_case)]
pub struct WalkerAlgorithmus {
    // Graph Information
    pub nodes: Vec<MyNode>,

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

#[allow(non_snake_case)]
impl WalkerAlgorithmus {
    pub fn new_from_file(file_path: Box<Path>) -> Result<WalkerAlgorithmus, String> {
        let graph_str =
            fs::read_to_string(file_path).expect("Should have been able to read the file");

        // allen <edge>-Elementen ein Label geben, damit Parsen geht
        let graph_str = graph_str.replace("<edge ", "<edge label=\"tree\" ");

        let (vec_node, vec_edge) = parse_graphml(&graph_str).map_err(|err| err.to_string())?;

        Ok(WalkerAlgorithmus {
            nodes: vec_node
                .iter()
                .map(|node| MyNode::new(node, &vec_node, &vec_edge))
                .collect::<Vec<MyNode>>(),
            LevelZeroPtr: Vec::new(),
            xTopAdjustment: 0.0,
            yTopAdjustment: 0.0,
            LevelSeperation: 10.0,
            MaxDepth: usize::MAX,
            SiblingSeperation: 5.0,
            SubtreeSeperation: 15.0,
        })
    }

    pub fn get_LevelSeperation(&self) -> f64 {
        self.LevelSeperation
    }

    pub fn get_SiblingSeperation(&self) -> f64 {
        self.SiblingSeperation
    }

    // Hilfsfunktionen
    fn get_index(&self, id: &str) -> Option<usize> {
        self.nodes.iter().position(|node| node.my_node.id == id)
    }

    pub fn POSITIONETREE(&mut self, root_id: &str) -> bool {
        let Some(root) = self.get_index(root_id) else {
            return false;
        };

        self.INITPREVNODELISZT();

        self.FIRSTWALK(root, 0);

        self.xTopAdjustment = self.nodes[root].XCOORD - self.nodes[root].PRELIM;
        self.yTopAdjustment = self.nodes[root].YCOORD;

        self.SECONDWALK(root, 0, 0.0)
    }

    fn FIRSTWALK(&mut self, Node: usize, Level: usize) {
        let Previous = self.GETPREVNODELEVEL(Level);

        self.nodes[Node].leftneigborst = Previous.map(|index| self.nodes[index].my_node.id.clone());

        self.STEPREVNODEATLEVEL(Level, Node);

        self.nodes[Node].MODIFIER = 0.0;

        if self.nodes[Node].firstchild.is_none() || Level == self.MaxDepth {
            if let Some(LeftSibling_id) = self.nodes[Node].leftsibling.clone() {
                let LeftSibling = self.get_index(&LeftSibling_id).unwrap();

                self.nodes[Node].PRELIM = self.nodes[LeftSibling].PRELIM
                    + self.SiblingSeperation
                    + self.MEANNODESIZE(LeftSibling, Node);
            } else {
                self.nodes[Node].PRELIM = 0.0;
            }
        } else {
            let Leftmost = self.nodes[Node]
                .firstchild
                .clone()
                .and_then(|id| self.get_index(&id))
                .unwrap();
            let mut Rightmost = Leftmost;

            self.FIRSTWALK(Leftmost, Level + 1);

            while self.nodes[Rightmost].rightsibling.is_some() {
                Rightmost = self.nodes[Rightmost]
                    .rightsibling
                    .clone()
                    .and_then(|id| self.get_index(&id))
                    .unwrap();

                self.FIRSTWALK(Rightmost, Level + 1);
            }

            let midpoint = (self.nodes[Leftmost].PRELIM + self.nodes[Rightmost].PRELIM) / 2.0;

            if let Some(LeftSibling_id) = self.nodes[Node].leftsibling.clone() {
                let left_sibling = self.get_index(&LeftSibling_id).unwrap();

                self.nodes[Node].PRELIM = self.nodes[left_sibling].PRELIM
                    + self.SiblingSeperation
                    + self.MEANNODESIZE(left_sibling, Node);
                self.nodes[Node].MODIFIER = self.nodes[Node].PRELIM - midpoint;
                self.APPORTION(Node, Level);
            } else {
                self.nodes[Node].PRELIM = midpoint;
            }
        }
    }

    pub fn SECONDWALK(&mut self, Node: usize, Level: usize, Modsum: f64) -> bool {
        let mut Result = true;

        if Level <= self.MaxDepth {
            let xTemp = self.xTopAdjustment + self.nodes[Node].PRELIM + Modsum;
            let yTemp = self.yTopAdjustment + (Level as f64 * self.LevelSeperation);

            if self.CHECKESTSRANGE(xTemp, yTemp) {
                self.nodes[Node].XCOORD = xTemp;
                self.nodes[Node].YCOORD = yTemp;

                if let Some(Firstchild_id) = self.nodes[Node].firstchild.clone() {
                    let Firstchild = self.get_index(&Firstchild_id).unwrap();
                    Result =
                        self.SECONDWALK(Firstchild, Level + 1, Modsum + self.nodes[Node].MODIFIER);
                }

                if Result && let Some(RightSibling_id) = self.nodes[Node].rightsibling.clone() {
                    let RightSibling = self.get_index(&RightSibling_id).unwrap();
                    // KORREKTUR: Der rechte Geschwisterknoten liegt auf derselben
                    // Ebene wie Node, also "Level" statt "Level + 1". Das PDF
                    // selbst schreibt (Figur 3) fälschlich "Level + 1" für
                    // beide rekursiven Aufrufe; mit "Level + 1" würde sich die
                    // Tiefe mit jedem Geschwisterknoten künstlich erhöhen, was
                    // Aesthetic 1 ("Nodes at the same level ... lie along a
                    // straight line") verletzt und zusätzlich MaxDepth-Vergleiche
                    // verfälscht.
                    Result = self.SECONDWALK(RightSibling, Level, Modsum);
                }
            } else {
                Result = false;
            }
        } else {
            Result = true;
        }
        Result
    }

    pub fn APPORTION(&mut self, Node: usize, Level: usize) {
        let mut Leftmost: Option<usize> = self.nodes[Node]
            .firstchild
            .clone()
            .and_then(|id| self.get_index(&id));

        let mut CompareDepth = 1;
        let DepthToStop = self.MaxDepth - Level;

        while Leftmost.is_some() && CompareDepth <= DepthToStop {
            let Leftmost_cur = Leftmost.unwrap();

            let Neighbor_cur = match self.nodes[Leftmost_cur]
                .leftneigborst
                .clone()
                .and_then(|id| self.get_index(&id))
            {
                Some(n) => n,
                None => break,
            };

            let mut LeftModesum = 0.0;
            let mut RightModesum = 0.0;

            let mut AncestorLeftmost = Leftmost_cur;
            let mut AncestorNeighbor = Neighbor_cur;

            // Verlasse eher die Schleife wenn nichts mehr gefunden wird
            for _ in 0..CompareDepth {
                let Some(AncestorLeftmost_id) = self.nodes[AncestorLeftmost].parent.clone() else {
                    break;
                };
                let Some(AncestorNeighbor_id) = self.nodes[AncestorNeighbor].parent.clone() else {
                    break;
                };

                AncestorLeftmost = self.get_index(&AncestorLeftmost_id).unwrap();
                AncestorNeighbor = self.get_index(&AncestorNeighbor_id).unwrap();

                RightModesum += self.nodes[AncestorLeftmost].MODIFIER;
                LeftModesum += self.nodes[AncestorNeighbor].MODIFIER;
            }

            let mut MoveDistance = self.nodes[Neighbor_cur].PRELIM
                + LeftModesum
                + self.SubtreeSeperation
                + self.MEANNODESIZE(Leftmost_cur, Neighbor_cur)
                - (self.nodes[Leftmost_cur].PRELIM + RightModesum);

            if MoveDistance > 0.0 {
                let mut TempPtr = Some(Node);
                let mut LeftSiblings = 0;

                while let Some(current) = TempPtr {
                    if current == AncestorNeighbor {
                        break;
                    }

                    LeftSiblings += 1;
                    TempPtr = self.nodes[current]
                        .leftsibling
                        .clone()
                        .and_then(|id| self.get_index(&id));
                }

                if TempPtr.is_some() {
                    let Portion = MoveDistance / LeftSiblings as f64;
                    TempPtr = Some(Node);
                    let mut TempPtr_Some = TempPtr.unwrap();

                    // KORREKTUR: "!=" statt "==". Im PDF steht an dieser
                    // Stelle (Figur 5, OCR-bedingt bzw. Druckfehler - an
                    // anderen Stellen desselben Algorithmus wird "≠" korrekt
                    // als "f ¢"/"f" transkribiert) fälschlich ein "=", wodurch
                    // die Schleife nie betreten würde, da TempPtr_Some direkt
                    // zu Beginn (= Node) so gut wie nie gleich AncestorNeighbor
                    // ist.
                    while TempPtr_Some != AncestorNeighbor {
                        self.nodes[TempPtr_Some].PRELIM += MoveDistance;
                        self.nodes[TempPtr_Some].MODIFIER += MoveDistance;
                        MoveDistance -= Portion;
                        let LeftSibling_id = self.nodes[TempPtr_Some].leftsibling.clone();
                        match LeftSibling_id {
                            Some(l) => TempPtr_Some = self.get_index(&l).unwrap(),
                            None => break,
                        }
                    }
                } else {
                    return;
                }
            }
            CompareDepth += 1;

            Leftmost = if self.nodes[Leftmost_cur].firstchild.is_none() {
                self.GETLEFTMOST(Node, 0, CompareDepth)
            } else {
                self.nodes[Leftmost_cur]
                    .firstchild
                    .clone()
                    .and_then(|id| self.get_index(&id))
            }
        }
    }

    pub fn GETLEFTMOST(&mut self, Node: usize, Level: usize, Depth: usize) -> Option<usize> {
        if Level >= Depth {
            Some(Node)
        } else if self.nodes[Node].firstchild.is_none() {
            None
        } else {
            let mut Rightmost = self.nodes[Node]
                .firstchild
                .clone()
                .and_then(|id| self.get_index(&id))
                .unwrap();

            let mut Leftmost = self.GETLEFTMOST(Rightmost, Level + 1, Depth);

            while Leftmost.is_none() && self.nodes[Rightmost].rightsibling.is_some() {
                Rightmost = self.nodes[Rightmost]
                    .rightsibling
                    .clone()
                    .and_then(|id| self.get_index(&id))
                    .unwrap();
                Leftmost = self.GETLEFTMOST(Rightmost, Level + 1, Depth);
            }

            Leftmost
        }
    }

    pub fn MEANNODESIZE(&mut self, _LeftNode: usize, _RightNode: usize) -> f64 {
        // Alle Knoten haben momentan die gleiche Breite.
        // RIGHTSIZE(left) + LEFTSIZE(right)
        1.0
    }

    pub fn CHECKESTSRANGE(&mut self, xValue: f64, yValue: f64) -> bool {
        xValue.is_finite() && yValue.is_finite()
    }

    pub fn INITPREVNODELISZT(&mut self) {
        self.LevelZeroPtr = vec![None; self.nodes.len() + 1];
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

        self.LevelZeroPtr[Level] = Some(self.nodes[Node].my_node.id.clone());
    }
}
