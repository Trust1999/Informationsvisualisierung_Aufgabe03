use crate::node::MyNode;
use graphml::parse_graphml;
use std::fs;
use std::path::Path;

#[allow(non_snake_case)]
pub struct ModifiedWalkerAlgorithmus {
    pub nodes: Vec<MyNode>,
    pub distance: f64,
}

#[allow(non_snake_case)]
impl ModifiedWalkerAlgorithmus {
    pub fn new_from_file(file_path: Box<Path>) -> Result<ModifiedWalkerAlgorithmus, String> {
        let graph_str =
            fs::read_to_string(file_path).expect("Should have been able to read the file");

        let graph_str = graph_str.replace("<edge ", "<edge label=\"tree\" ");

        let (vec_node, vec_edge) = parse_graphml(&graph_str).map_err(|err| err.to_string())?;

        Ok(ModifiedWalkerAlgorithmus {
            nodes: vec_node
                .iter()
                .map(|node| MyNode::new(node, &vec_node, &vec_edge))
                .collect::<Vec<MyNode>>(),
            distance: 5.0,
        })
    }

    /// Horizontaler Abstand zwischen Geschwistern.
    pub fn get_SiblingSeperation(&self) -> f64 {
        self.distance
    }

    /// Vertikaler Abstand zwischen Ebenen (SECONDWALK verwendet die Tiefe).
    pub fn get_LevelSeperation(&self) -> f64 {
        5.0
    }

    fn get_index(&self, id: &str) -> Option<usize> {
        self.nodes.iter().position(|node| node.my_node.id == id)
    }

    pub fn TREELAYOUT(&mut self, root_id: &str) {
        for (i, v) in self.nodes.iter_mut().enumerate() {
            v.MODIFIER = 0.0;
            v.thread = None;
            v.ancestor = i;
            v.change = 0.0;
            v.shift = 0.0;
            v.PRELIM = 0.0;
            v.XCOORD = 0.0;
            v.YCOORD = 0.0;
        }

        let Some(r) = self.get_index(root_id) else {
            return;
        };

        self.FIRSTWALK(r);
        self.SECONDWALK(r, -self.nodes[r].PRELIM);
    }

    fn FIRSTWALK(&mut self, v: usize) {
        /*
        Blätter mit leftsibling bekommen PRELIM = 0.0:
        Wenn layer.2.1-2 ein Blatt ist und layer.2.1-1 sein linker Nachbar (w), haben beide weder Kinder noch Threads.
        In APPORTION sind NEXTRIGHT(v_minus_i) und NEXTLEFT(v_plus_i) daher None, sodass die while-Schleife übersprungen
        wird. Weil FIRSTWALK für Blätter pauschal PRELIM = 0.0 setzt, bleiben layer.2.1-1 bis layer.2.1-6 alle bei
        PRELIM = 0.0 und erhalten nach SECONDWALK denselben X-Wert (-8.75).
        In Walkers / Buchheims Algorithmus (Abschnitt 3 & Anhang A, FIRSTWALK) erhält ein Knoten mit linkem
        Geschwisterknoten w als vorläufige Position prelim(w) + distance (falls er kein innerer Knoten mit midpoint ist,
        wird dieser Wert genutzt; bei Blättern bleibt prelim(w) + distance erhalten).
        */
        if self.nodes[v].firstchild.is_none() {
            if let Some(w_id) = self.nodes[v].leftsibling.as_ref() {
                if let Some(w) = self.get_index(w_id) {
                    self.nodes[v].PRELIM = self.nodes[w].PRELIM + self.distance;
                } else {
                    self.nodes[v].PRELIM = 0.0;
                }
            } else {
                self.nodes[v].PRELIM = 0.0;
            }
        } else {
            let mut defaultAncestor = self.nodes[v]
                .firstchild
                .as_ref()
                .and_then(|id| self.get_index(id))
                .unwrap();

            for w_id in self.nodes[v].children.clone().unwrap() {
                let w = self.get_index(&w_id).unwrap();
                self.FIRSTWALK(w);
                // Rückgabewert mit default Ancestor
                defaultAncestor = self.APPORTION(w, defaultAncestor);
            }

            self.EXECUTESHIFTS(v);

            let firstchild = self.nodes[v]
                .firstchild
                .as_ref()
                .and_then(|id| self.get_index(id))
                .unwrap();

            let lastchild = self.nodes[v]
                .lastchild
                .as_ref()
                .and_then(|id| self.get_index(id))
                .unwrap();

            let midpoint = 0.5 * (self.nodes[firstchild].PRELIM + self.nodes[lastchild].PRELIM);

            if let Some(w_id) = self.nodes[v].leftsibling.as_ref() {
                let w = self.get_index(w_id).unwrap();
                self.nodes[v].PRELIM = self.nodes[w].PRELIM + self.distance;
                self.nodes[v].MODIFIER = self.nodes[v].PRELIM - midpoint;
            } else {
                self.nodes[v].PRELIM = midpoint;
            }
        }
    }

    // Änderung return defaultAncestor
    fn APPORTION(&mut self, v: usize, mut defaultAncestor: usize) -> usize {
        if let Some(w_id) = self.nodes[v].leftsibling.as_ref() {
            let w = self.get_index(w_id).unwrap();

            let mut v_plus_i = v;
            let mut v_plus_0 = v;
            let mut v_minus_i = w;

            let mut v_minus_0 = self.nodes[v_plus_i]
                .parent
                .as_ref()
                .and_then(|pid| self.get_index(pid))
                .and_then(|p_idx| self.nodes[p_idx].firstchild.as_ref())
                .and_then(|fc_id| self.get_index(fc_id))
                .unwrap_or(w);

            let mut s_plus_i = self.nodes[v_plus_i].MODIFIER;
            let mut s_plus_0 = self.nodes[v_plus_0].MODIFIER;
            let mut s_minus_i = self.nodes[v_minus_i].MODIFIER;
            let mut s_minus_0 = self.nodes[v_minus_0].MODIFIER;

            while let (Some(v_minus_i_id), Some(v_plus_i_id)) =
                (self.NEXTRIGHT(v_minus_i), self.NEXTLEFT(v_plus_i))
            {
                v_minus_i = v_minus_i_id;
                v_plus_i = v_plus_i_id;
                if let Some(v_minus_0_id) = self.NEXTLEFT(v_minus_0) {
                    v_minus_0 = v_minus_0_id;
                }
                if let Some(v_plus_0_id) = self.NEXTRIGHT(v_plus_0) {
                    v_plus_0 = v_plus_0_id;
                }

                self.nodes[v_plus_0].ancestor = v;

                let shift = (self.nodes[v_minus_i].PRELIM + s_minus_i)
                    - (self.nodes[v_plus_i].PRELIM + s_plus_i)
                    + self.distance;

                if shift > 0.0 {
                    let result = self.ANCESTOR(v_minus_i, v, defaultAncestor);
                    self.MOVESUBTREE(result, v, shift);
                    s_plus_i += shift;
                    s_plus_0 += shift;
                }

                s_minus_i += self.nodes[v_minus_i].MODIFIER;
                s_plus_i += self.nodes[v_plus_i].MODIFIER;
                s_minus_0 += self.nodes[v_minus_0].MODIFIER;
                s_plus_0 += self.nodes[v_plus_0].MODIFIER;
            }

            if let Some(v_minus_i_id) = self.NEXTRIGHT(v_minus_i)
                && self.NEXTRIGHT(v_plus_0).is_none()
            {
                self.nodes[v_plus_0].thread = Some(v_minus_i_id);
                self.nodes[v_plus_0].MODIFIER += s_minus_i - s_plus_0;
            }

            if let Some(v_plus_i_id) = self.NEXTLEFT(v_plus_i)
                && self.NEXTLEFT(v_minus_0).is_none()
            {
                self.nodes[v_minus_0].thread = Some(v_plus_i_id);
                self.nodes[v_minus_0].MODIFIER += s_plus_i - s_minus_0;
                defaultAncestor = v;
            }
        }

        // Änderung return defaultAncestor
        defaultAncestor
    }

    fn NEXTLEFT(&self, v: usize) -> Option<usize> {
        if let Some(leftmost_id) = self.nodes[v].firstchild.as_ref() {
            self.get_index(leftmost_id)
        } else {
            self.nodes[v].thread
        }
    }

    fn NEXTRIGHT(&self, v: usize) -> Option<usize> {
        if let Some(rightmost_id) = &self.nodes[v].lastchild.as_ref() {
            self.get_index(rightmost_id)
        } else {
            self.nodes[v].thread
        }
    }

    fn MOVESUBTREE(&mut self, w_minus: usize, w_plus: usize, shift: f64) {
        let subtrees = self.nodes[w_plus].number - self.nodes[w_minus].number;
        self.nodes[w_plus].change -= shift / subtrees as f64;
        self.nodes[w_plus].shift += shift;

        self.nodes[w_minus].change += shift / subtrees as f64;

        self.nodes[w_plus].PRELIM += shift;
        self.nodes[w_plus].MODIFIER += shift;
    }

    fn EXECUTESHIFTS(&mut self, v: usize) {
        let mut shift = 0.0;
        let mut change = 0.0;

        if let Some(mut children) = self.nodes[v].children.clone() {
            children.reverse();

            for w_id in children {
                let w = self.get_index(&w_id).unwrap();

                self.nodes[w].PRELIM += shift;
                self.nodes[w].MODIFIER += shift;
                change += self.nodes[w].change;
                shift = shift + self.nodes[w].shift + change;
            }
        }
    }

    fn ANCESTOR(&self, v_minus_i: usize, v: usize, defaultAncestor: usize) -> usize {
        let ancestor_v_minus_i = self.nodes[v_minus_i].ancestor;

        if self.nodes[ancestor_v_minus_i].parent == self.nodes[v].parent {
            ancestor_v_minus_i
        } else {
            defaultAncestor
        }
    }

    fn SECONDWALK(&mut self, v: usize, m: f64) {
        self.nodes[v].XCOORD = self.nodes[v].PRELIM + m;
        self.nodes[v].YCOORD = self.nodes[v].depth as f64;

        if let Some(children) = self.nodes[v].children.clone() {
            for w_id in children {
                let w = self.get_index(&w_id).unwrap();
                self.SECONDWALK(w, m + self.nodes[v].MODIFIER);
            }
        }
    }
}
