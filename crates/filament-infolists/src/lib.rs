use filament_schemas::Node;

pub struct TextEntry {
    name: String,
    label: String,
}
impl TextEntry {
    pub fn make(name: impl Into<String>) -> Self {
        let name = name.into();
        Self {
            label: name.clone(),
            name,
        }
    }
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn label_value(&self) -> &str {
        &self.label
    }
    pub fn node(self) -> Node {
        Node::Text {
            key: self.name,
            label: self.label,
        }
    }
}
