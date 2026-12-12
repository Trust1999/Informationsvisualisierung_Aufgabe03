use graphml::{Edge, Node};

pub struct MyNode{
    pub my_node: Node,
    pub parent_id: Option<String>,
    pub firstchild: Option<String>,
    pub leftsibling: Option<String>,
    pub rightsibling: Option<String>,
    pub leftneigborst: Option<String>,

    pub depth: usize,

    // Die aktuelle x-Kordinate des Aktuellen Knotens
    pub XCOORD: f64,
    // Die aktuelle y-Kordinate des Aktuellen Knotens
    pub YCOORD: f64,
    // Die vorläufige x-Kordinate des Aktuellen Knotens
    pub PRELIM: f64,
    // Der Modifier Wert des Aktuellen Knotens
    pub MODIFIER: f64,
}

impl MyNode{

    pub fn new(
        node: &Node,
        nodes: &Vec<Node>,
        edges: &Vec<Edge>
    ) -> MyNode{
        let parent_id = Self::PARENT(&node, nodes, edges);
        let firstchild = Self::FIRSTCHILD(&node, nodes, edges);
        let leftsibling = Self::LEFTSIBLING(&node, &parent_id, nodes, edges);
        let rightsibling = Self::RIGHTSIBLING(&node, &parent_id, nodes, edges);
        let leftneigborst = Self::LEFTSIBLING(&node, &parent_id, nodes, edges);
        let depth = Self::depth(&node, nodes, edges);

        MyNode{
            my_node: node.clone(),
            parent_id,
            firstchild,
            leftsibling,
            rightsibling,
            leftneigborst,
            depth,
            XCOORD: 0.0,
            YCOORD: 0.0,
            PRELIM: 0.0,
            MODIFIER: 0.0,
        }
    }

    // Hilfsfunktion um die IDs in Vec<u32> umzuwandeln um die zu vergleichen
    fn id_to_numbers(id: &str) -> Vec<u32> {
        id.split(|c: char| !c.is_ascii_digit())
            .filter_map(|part| part.parse::<u32>().ok())
            .collect()
    }

    // Der Parent des Aktuellen Node
    fn PARENT(
        node: &Node,
        nodes: &Vec<Node>,
        edges: &Vec<Edge>
    ) -> Option<String> {
        let edge = edges.iter()
            .find(|edge| edge.target == node.id)?;

        nodes.iter()
            .find(|n| n.id == edge.source)
            .map(|n| n.id.clone())
    }

    // Das leftmost Node des Aktuellen Node
    pub fn FIRSTCHILD(
        node: &Node,
        nodes: &Vec<Node>,
        edges: &Vec<Edge>
    ) -> Option<String> {
        let edge = edges.iter()
            .filter(|edge| edge.source == node.id)
            .min_by_key(|edge| Self::id_to_numbers(&edge.target))?;

        nodes.iter()
            .find(|n| n.id == edge.target)
            .map(|n| n.id.clone())
    }

    // Das nähste Linke Geschwisterchen des Aktuellen Node
    pub fn LEFTSIBLING(
        node: &Node,
        parent_id: &Option<String>,
        nodes: &Vec<Node>,
        edges: &Vec<Edge>
    ) -> Option<String> {
        let parent_id = parent_id.as_ref()?;

        let mut children: Vec<&Node> = edges.iter()
            .filter(|edge| edge.source == *parent_id)
            .filter_map(|edge| {
                nodes.iter().find(|n| n.id == edge.target)
            })
            .collect();

        children.sort_by_key(|n| Self::id_to_numbers(&n.id));

        let index = children.iter()
            .position(|n| n.id == node.id)?;

        if index == 0 {
            None
        } else {
            Some(children[index - 1].id.clone())
        }
    }

    // Das nähste Rechte Geschwisterchen des Aktuellen Node
    pub fn RIGHTSIBLING(
        node: &Node,
        parent_id: &Option<String>,
        nodes: &Vec<Node>,
        edges: &Vec<Edge>
    ) -> Option<String> {
        let parent_id = parent_id.as_ref()?;

        let mut children: Vec<&Node> = edges.iter()
            .filter(|edge| edge.source == *parent_id)
            .filter_map(|edge| {
                nodes.iter().find(|n| n.id == edge.target)
            })
            .collect();

        children.sort_by_key(|n| Self::id_to_numbers(&n.id));

        let index = children.iter()
            .position(|n| n.id == node.id)?;

        if index + 1 >= children.len() {
            None
        } else {
            Some(children[index + 1].id.clone())
        }
    }

    // Der Nächste linke Nachbar der Aktuellen Knotens
    pub fn LEFTNEIGBORST(
        node: &Node,
        parent_id: &Option<String>,
        nodes: &Vec<Node>,
        edges: &Vec<Edge>
    ) -> Option<String> {
        let parent_id = parent_id.as_ref()?;

        Option::None
    }

    // Bestimmt die Tiefe eines Knotens
    fn depth(
        node: &Node,
        nodes: &Vec<Node>,
        edges: &Vec<Edge>
    ) -> usize {

        let mut depth: usize = 0;
        let mut id = node.id.clone();

        loop {
            let edge = edges.iter()
                .find(|edge| edge.target == id);

            match edge {
                Some(edge) => {
                    let parent = nodes.iter()
                        .find(|n| n.id == edge.source);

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