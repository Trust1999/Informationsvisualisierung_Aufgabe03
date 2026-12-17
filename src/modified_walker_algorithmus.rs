use crate::node::MyNode;
use graphml::parse_graphml;
use std::fs;
use std::path::Path;

#[allow(non_snake_case)]
pub struct ModifiedWalkerAlgorithmus {
    // Graph Information
    pub nodes: Vec<MyNode>,

    //  Global Variable
    distance: f64,
}

#[allow(non_snake_case)]
impl ModifiedWalkerAlgorithmus {
    pub fn new_from_file(file_path: Box<Path>) -> Result<ModifiedWalkerAlgorithmus, String> {
        let graph_str =
            fs::read_to_string(file_path).expect("Should have been able to read the file");

        // allen <edge>-Elementen ein Label geben, damit Parsen geht
        let graph_str = graph_str.replace("<edge ", "<edge label=\"tree\" ");

        let (vec_node, vec_edge) = parse_graphml(&graph_str).map_err(|err| err.to_string())?;

        Ok(ModifiedWalkerAlgorithmus {
            nodes: vec_node
                .iter()
                .map(|node| MyNode::new(node, &vec_node, &vec_edge))
                .collect::<Vec<MyNode>>(),
            distance: 0.0,
        })
    }

    // Hilfsfunktionen
    fn get_index(&self, id: &str) -> Option<usize> {
        self.nodes.iter().position(|node| node.my_node.id == id)
    }

    pub fn TREELAYOUT(&mut self, root_id: &str) {

        for (i, v) in self.nodes.iter_mut().enumerate() {
            v.MODIFIER = 0.0;
            v.thread = 0;
            v.ancestor = i;
        }

        let Some(root) = self.get_index(root_id) else {
            return
        };

        self.FIRSTWALK(root);

        self.SECONDWALK(root, -self.nodes[root].PRELIM);
    }

    fn FIRSTWALK(&mut self, v: usize) {
        if self.nodes[v].firstchild.is_none(){
            self.nodes[v].PRELIM = 0.0;
        }
        else {
            let defaultAncestor = self.nodes[v]
                .firstchild
                .clone()
                .and_then(|id| self.get_index(&id))
                .unwrap();

            for w_id in self.nodes[v].children.clone().unwrap(){
                let w = self.get_index(&w_id).unwrap();
                self.FIRSTWALK(w);
                self.APPORTION(w, defaultAncestor);
            }
            self.EXECUTESHIFTS(v);


            let firstchild = defaultAncestor;
            let lastchild = self.nodes[v]
                .lastchild
                .clone()
                .and_then(|id| self.get_index(&id))
                .unwrap();
            let midpoint = 1.0/2.0 * (self.nodes[firstchild].PRELIM + self.nodes[lastchild].PRELIM);

            if let Some(w_id) = self.nodes[v].leftsibling.clone(){
                let w = self.get_index(&w_id).unwrap();
                self.nodes[v].PRELIM = self.nodes[w].PRELIM + self.distance;
                self.nodes[v].MODIFIER = self.nodes[v].PRELIM - midpoint;
            }
            else {
                self.nodes[v].PRELIM = midpoint;
            }
        }
    }

    fn APPORTION(&mut self, v: usize, mut defaultAncestor: usize) {
        if let Some(w_id) = self.nodes[v].leftsibling.clone(){
            let w = self.get_index(&w_id).unwrap();
            let mut v_plus_i = v;
            let mut v_plus_0 = v;
            let mut v_minus_i = w;
            let mut v_minus_0 = self.nodes[v].leftsibling.clone()
                .and_then(|id| self.get_index(&id))
                .unwrap();
            let mut s_plus_i = self.nodes[v_plus_i].MODIFIER;
            let mut s_plus_0 = self.nodes[v_plus_0].MODIFIER;
            let mut s_minus_i = self.nodes[v_minus_i].MODIFIER;
            let mut s_minus_0 = self.nodes[v_minus_0].MODIFIER;

            while self.NEXTRIGHT(v_minus_i) != 0 && self.NEXTLEFT(v_plus_i) != 0 {
                v_minus_i = self.NEXTRIGHT(v_minus_i);
                v_plus_i = self.NEXTLEFT(v_plus_i);
                v_minus_0 = self.NEXTLEFT(v_minus_0);
                v_plus_0 = self.NEXTRIGHT(v_plus_0);

                self.nodes[v_minus_i].ancestor = v;
                let shift = (self.nodes[v_minus_i].PRELIM + s_minus_i)
                    - (self.nodes[v_plus_0].PRELIM + s_plus_i)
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

            if self.NEXTRIGHT(v_minus_i) != 0 && self.NEXTLEFT(v_plus_0) != 0 {
                self.nodes[v_plus_0].thread = self.NEXTRIGHT(v_minus_i);
                self.nodes[v_plus_0].MODIFIER = self.nodes[v_plus_0].MODIFIER + s_minus_i - s_plus_0;
            }
            if self.NEXTRIGHT(v_plus_i) != 0 && self.NEXTLEFT(v_minus_0) != 0 {
                self.nodes[v_minus_0].thread = self.NEXTLEFT(v_plus_i);
                self.nodes[v_minus_0].MODIFIER = self.nodes[v_minus_0].MODIFIER + s_plus_i - s_minus_0;
                defaultAncestor = v;
            }
        }
    }

    fn NEXTLEFT(&mut self, v: usize) -> usize {
        if let Some(leftmost_id) = self.nodes[v].firstchild.clone(){
            self.get_index(&leftmost_id).unwrap()
        }
        else {
            self.nodes[v].thread
        }
    }

    fn NEXTRIGHT(&mut self, v: usize) -> usize {
        if let Some(rightmost_id) = self.nodes[v].lastchild.clone(){
            self.get_index(&rightmost_id).unwrap()
        }
        else {
            self.nodes[v].thread
        }
    }

    fn MOVESUBTREE(&mut self, w_minus: usize, w_plus: usize, shift: f64) {
        let subtree = self.nodes[w_plus].number - self.nodes[w_minus].number;
        self.nodes[w_plus].change = self.nodes[w_plus].change - (shift / subtree);
        self.nodes[w_plus].shift += shift;

        self.nodes[w_minus].change = self.nodes[w_minus].change - (shift / subtree);
        self.nodes[w_plus].PRELIM += shift;
        self.nodes[w_plus].MODIFIER += shift;
    }

    fn EXECUTESHIFTS(&mut self, v: usize) {
        let mut shift = 0.0;
        let mut change = 0.0;

        match self.nodes[v].children.clone() {
            Some(mut children) => {
                children.reverse();

                for w_id in children {
                    let w = self.get_index(&w_id).unwrap();

                    self.nodes[w].PRELIM = self.nodes[w].PRELIM + shift;
                    self.nodes[w].MODIFIER = self.nodes[w].PRELIM + shift;
                    change += self.nodes[w].change;
                    shift = shift + self.nodes[w].shift + change;
                }
            }
            None => return,
        }
    }

    fn ANCESTOR(&mut self, v_minus_i: usize, v:usize, defaultAncestor: usize) -> usize {
        let ancestor_v_minus_i = self.nodes[v_minus_i].ancestor;
        if self.nodes[ancestor_v_minus_i].parent == self.nodes[v].parent {
            ancestor_v_minus_i
        }
        else {
            defaultAncestor
        }
    }

    fn SECONDWALK(&mut self, v: usize, m: f64) {
        self.nodes[v].XCOORD = self.nodes[v].PRELIM + m;
        self.nodes[v].YCOORD = self.nodes[v].depth as f64;

        match self.nodes[v].children.clone() {
            Some(children) => {
                for w_id in children {
                    let w = self.get_index(&w_id).unwrap();
                    self.SECONDWALK(w, m + self.nodes[v].MODIFIER);
                }
            }
            None => return,
        }
    }

}
