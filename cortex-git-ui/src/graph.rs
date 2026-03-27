//! Git commit graph types.

use serde::{Deserialize, Serialize};

/// A node in the commit graph.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GraphNode {
    pub id: String,
    pub short_id: String,
    pub message: String,
    pub author: String,
    pub timestamp: i64,
    pub x: u32,
    pub y: u32,
    pub parents: Vec<String>,
}

impl GraphNode {
    pub fn new(
        id: impl Into<String>,
        short_id: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            short_id: short_id.into(),
            message: message.into(),
            author: String::new(),
            timestamp: 0,
            x: 0,
            y: 0,
            parents: Vec::new(),
        }
    }
}

/// An edge connecting commits in the graph.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GraphEdge {
    pub from_id: String,
    pub to_id: String,
    pub color_index: usize,
}

/// A lane in the graph visualization.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GraphLane {
    pub index: usize,
    pub active: bool,
}

/// State for the commit graph viewer.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CommitGraphState {
    pub nodes: Vec<GraphNode>,
    pub edges: Vec<GraphEdge>,
    pub lanes_count: usize,
    pub scroll_offset: u32,
    pub selected_node: Option<String>,
    pub hover_node: Option<String>,
}

impl CommitGraphState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn find_node(&self, id: &str) -> Option<&GraphNode> {
        self.nodes.iter().find(|n| n.id == id || n.short_id == id)
    }

    pub fn find_node_mut(&mut self, id: &str) -> Option<&mut GraphNode> {
        self.nodes
            .iter_mut()
            .find(|n| n.id == id || n.short_id == id)
    }

    pub fn descendants(&self, id: &str) -> Vec<&GraphNode> {
        self.nodes
            .iter()
            .filter(|n| n.parents.contains(&id.to_string()))
            .collect()
    }

    pub fn ancestors(&self, id: &str) -> Vec<&GraphNode> {
        let mut result = Vec::new();
        if let Some(node) = self.find_node(id) {
            for parent_id in &node.parents {
                if let Some(parent) = self.find_node(parent_id) {
                    result.push(parent);
                }
            }
        }
        result
    }

    pub fn select(&mut self, id: Option<&str>) {
        self.selected_node = id.map(|s| s.to_string());
    }

    pub fn clear(&mut self) {
        self.nodes.clear();
        self.edges.clear();
        self.lanes_count = 0;
        self.scroll_offset = 0;
        self.selected_node = None;
        self.hover_node = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_graph_node_new() {
        let node = GraphNode::new("abc123", "abc", "test commit");
        assert_eq!(node.id, "abc123");
        assert_eq!(node.short_id, "abc");
        assert_eq!(node.message, "test commit");
    }

    #[test]
    fn test_graph_edge() {
        let edge = GraphEdge {
            from_id: "parent".into(),
            to_id: "child".into(),
            color_index: 0,
        };
        assert_eq!(edge.from_id, "parent");
    }

    #[test]
    fn test_commit_graph_state_find() {
        let mut state = CommitGraphState::new();
        state.nodes.push(GraphNode::new("abc", "a", "first"));
        state.nodes.push(GraphNode::new("def", "d", "second"));
        state.nodes.last_mut().unwrap().parents.push("abc".into());

        let found = state.find_node("abc");
        assert!(found.is_some());
        assert_eq!(found.unwrap().message, "first");
    }

    #[test]
    fn test_commit_graph_state_descendants() {
        let mut state = CommitGraphState::new();
        state.nodes.push(GraphNode::new("parent", "p", "parent"));
        state.nodes.push(GraphNode::new("child", "c", "child"));
        state
            .nodes
            .last_mut()
            .unwrap()
            .parents
            .push("parent".into());

        let descendants = state.descendants("parent");
        assert_eq!(descendants.len(), 1);
    }

    #[test]
    fn test_commit_graph_state_ancestors() {
        let mut state = CommitGraphState::new();
        state.nodes.push(GraphNode::new("parent", "p", "parent"));
        state.nodes.push(GraphNode::new("child", "c", "child"));
        state
            .nodes
            .last_mut()
            .unwrap()
            .parents
            .push("parent".into());

        let ancestors = state.ancestors("child");
        assert_eq!(ancestors.len(), 1);
        assert_eq!(ancestors[0].id, "parent");
    }
}
