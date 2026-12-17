use graphml::{Edge, Node};

#[allow(non_snake_case)]
pub struct MyNode {
    pub my_node: Node,
    pub parent: Option<String>,
    pub firstchild: Option<String>,
    pub leftsibling: Option<String>,
    pub rightsibling: Option<String>,
    pub leftneigborst: Option<String>,

    pub depth: usize,

    // Parameter Walker
    // Die aktuelle x-Kordinate des Aktuellen Knotens
    pub XCOORD: f64,
    // Die aktuelle y-Kordinate des Aktuellen Knotens
    pub YCOORD: f64,
    // Die vorläufige x-Kordinate des Aktuellen Knotens
    pub PRELIM: f64,
    // Der Modifier Wert des Aktuellen Knotens
    pub MODIFIER: f64,

    // Parameter Modified Walker
    pub thread: Option<usize>,
    pub children: Option<Vec<String>>,
    pub lastchild: Option<String>,
    pub change: f64,
    pub shift: f64,
    pub number: usize,
    pub ancestor: usize,
}

#[allow(non_snake_case)]
impl MyNode {
    pub fn new(node: &Node, nodes: &[Node], edges: &[Edge]) -> MyNode {
        let parent = Self::PARENT(node, nodes, edges);
        let firstchild = Self::FIRSTCHILD(node, nodes, edges);
        let leftsibling = Self::LEFTSIBLING(node, &parent, nodes, edges);
        let rightsibling = Self::RIGHTSIBLING(node, &parent, nodes, edges);
        let depth = Self::depth(node, nodes, edges);

        let thread = None;
        let children = Self::CHILDREN(node, nodes, edges);
        let lastchild = Self::LASTCHILD(node, nodes, edges);
        let change = 0.0;
        let shift = 0.0;
        let number = Self::NUMBER(node, &parent, nodes, edges);
        let ancestor = 0;

        MyNode {
            my_node: node.clone(),
            parent,
            firstchild,
            leftsibling,
            rightsibling,
            leftneigborst: None,
            depth,

            XCOORD: 0.0,
            YCOORD: 0.0,
            PRELIM: 0.0,
            MODIFIER: 0.0,

            thread,
            children,
            lastchild,
            change,
            shift,
            number,
            ancestor,
        }
    }

    // Hilfsfunktion um die IDs in Vec<u32> umzuwandeln um die zu vergleichen
    fn id_to_numbers(id: &str) -> Vec<u32> {
        id.split(|c: char| !c.is_ascii_digit())
            .filter_map(|part| part.parse::<u32>().ok())
            .collect()
    }

    // Der Parent des Aktuellen Node
    fn PARENT(node: &Node, nodes: &[Node], edges: &[Edge]) -> Option<String> {
        let edge = edges.iter().find(|edge| edge.target == node.id)?;

        nodes
            .iter()
            .find(|n| n.id == edge.source)
            .map(|n| n.id.clone())
    }

    // Das leftmost Node des Aktuellen Node
    fn FIRSTCHILD(node: &Node, nodes: &[Node], edges: &[Edge]) -> Option<String> {
        let edge = edges
            .iter()
            .filter(|edge| edge.source == node.id)
            .min_by_key(|edge| Self::id_to_numbers(&edge.target))?;

        nodes
            .iter()
            .find(|n| n.id == edge.target)
            .map(|n| n.id.clone())
    }

    // Das nähste Linke Geschwisterchen des Aktuellen Node
    fn LEFTSIBLING(
        node: &Node,
        parent_id: &Option<String>,
        nodes: &[Node],
        edges: &[Edge],
    ) -> Option<String> {
        let parent_id = parent_id.as_ref()?;

        let mut children: Vec<&Node> = edges
            .iter()
            .filter(|edge| edge.source == *parent_id)
            .filter_map(|edge| nodes.iter().find(|n| n.id == edge.target))
            .collect();

        children.sort_by_key(|n| Self::id_to_numbers(&n.id));

        let index = children.iter().position(|n| n.id == node.id)?;

        if index == 0 {
            None
        } else {
            Some(children[index - 1].id.clone())
        }
    }

    // Das nähste Rechte Geschwisterchen des Aktuellen Node
    fn RIGHTSIBLING(
        node: &Node,
        parent_id: &Option<String>,
        nodes: &[Node],
        edges: &[Edge],
    ) -> Option<String> {
        let parent_id = parent_id.as_ref()?;

        let mut children: Vec<&Node> = edges
            .iter()
            .filter(|edge| edge.source == *parent_id)
            .filter_map(|edge| nodes.iter().find(|n| n.id == edge.target))
            .collect();

        children.sort_by_key(|n| Self::id_to_numbers(&n.id));

        let index = children.iter().position(|n| n.id == node.id)?;

        if index + 1 >= children.len() {
            None
        } else {
            Some(children[index + 1].id.clone())
        }
    }

    fn CHILDREN(
        node: &Node,
        nodes: &[Node],
        edges: &[Edge]
    ) -> Option<Vec<String>> {
        let mut children: Vec<String> = edges
            .iter()
            .filter(|edge| edge.source == *node.id)
            .filter_map(|edge| nodes.iter().find(|n| n.id == edge.target))
            .map(|n| n.id.clone())
            .collect();

        children.sort_by_key(|id| Self::id_to_numbers(id));

        if children.is_empty() {
            None
        } else {
            Some(children)
        }
    }

    // Das rightmost Node des Aktuellen Node
    fn LASTCHILD(
        node: &Node,
        nodes: &[Node],
        edges: &[Edge]
    ) -> Option<String> {
        let edge = edges
            .iter()
            .filter(|edge| {
                edge.source == node.id && nodes.iter().any(|n| n.id == edge.target)
            })
            .max_by_key(|edge| Self::id_to_numbers(&edge.target))?;

        Some(edge.target.clone())
    }

    fn NUMBER(
        node: &Node,
        parent_id: &Option<String>,
        nodes: &[Node],
        edges: &[Edge],
    ) -> usize {
        let Some(parent_id) = parent_id.as_ref() else {
            return 0;
        };

        let mut siblings: Vec<&Node> = edges
            .iter()
            .filter(|edge| edge.source == *parent_id)
            .filter_map(|edge| nodes.iter().find(|n| n.id == edge.target))
            .collect();

        siblings.sort_by_key(|n| Self::id_to_numbers(&n.id));
        siblings.iter().position(|n| n.id == node.id).unwrap_or(0)
    }

    fn depth(node: &Node, nodes: &[Node], edges: &[Edge]) -> usize {
        let mut depth: usize = 0;
        let mut id = node.id.clone();

        loop {
            let edge = edges.iter().find(|edge| edge.target == id);

            match edge {
                Some(edge) => {
                    let parent = nodes.iter().find(|n| n.id == edge.source);

                    match parent {
                        Some(parent) => {
                            id = parent.id.clone();
                            depth += 1;
                        }
                        None => break,
                    }
                }
                None => break,
            }
        }
        depth
    }
}

