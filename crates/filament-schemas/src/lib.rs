//! Layout nodes of a panel page. Serialized and drawn by the React renderer.
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Node {
    Section {
        label: String,
        children: Vec<Node>,
    },
    Tabs {
        tabs: Vec<Tab>,
    },
    Grid {
        columns: u8,
        children: Vec<Node>,
    },
    Field {
        key: String,
        component: String,
        props: serde_json::Value,
    },
    Text {
        key: String,
        label: String,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Tab {
    pub label: String,
    pub children: Vec<Node>,
}

#[derive(Debug, Clone, Default)]
pub struct Schema {
    nodes: Vec<Node>,
}

impl Schema {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn components(mut self, nodes: impl IntoIterator<Item = Node>) -> Self {
        self.nodes.extend(nodes);
        self
    }
    pub fn nodes(&self) -> &[Node] {
        &self.nodes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_section_round_trips_through_json() {
        let node = Node::Section {
            label: "Post".into(),
            children: vec![],
        };
        let json = serde_json::to_string(&node).unwrap();
        assert!(json.contains("\"type\":\"section\""));
        let back: Node = serde_json::from_str(&json).unwrap();
        assert_eq!(back, node);
    }
}
