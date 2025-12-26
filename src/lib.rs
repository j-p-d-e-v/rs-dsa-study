pub mod dfs;

#[derive(Debug, Clone)]
pub struct Node {
    pub id: char,
}

#[derive(Debug, Clone)]
pub struct Edge {
    pub from: char,
    pub to: char,
}

#[derive(Debug, Clone)]
pub struct Graph {
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
}
