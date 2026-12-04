//! Form fields. Each builder becomes a schema node the renderer already knows.
use filament_schemas::Node;
use serde_json::json;

pub struct TextInput {
    name: String,
    required: bool,
    max_length: Option<u32>,
    live: bool,
    numeric: bool,
}
impl TextInput {
    pub fn make(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            required: false,
            max_length: None,
            live: false,
            numeric: false,
        }
    }
    pub fn required(mut self) -> Self {
        self.required = true;
        self
    }
    pub fn max_length(mut self, length: u32) -> Self {
        self.max_length = Some(length);
        self
    }
    pub fn live(mut self) -> Self {
        self.live = true;
        self
    }
    pub fn numeric(mut self) -> Self {
        self.numeric = true;
        self
    }
    pub fn node(self) -> Node {
        Node::Field {
            key: self.name.clone(),
            component: "text-input".into(),
            props: json!({
                "name": self.name,
                "required": self.required,
                "maxLength": self.max_length,
                "live": self.live,
                "numeric": self.numeric,
            }),
        }
    }
}

pub struct Select {
    name: String,
    options: Vec<(String, String)>,
    searchable: bool,
}
impl Select {
    pub fn make(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            options: vec![],
            searchable: false,
        }
    }
    pub fn options<V: Into<String>, L: Into<String>>(mut self, options: Vec<(V, L)>) -> Self {
        self.options = options
            .into_iter()
            .map(|(value, label)| (value.into(), label.into()))
            .collect();
        self
    }
    pub fn searchable(mut self) -> Self {
        self.searchable = true;
        self
    }
    pub fn node(self) -> Node {
        Node::Field {
            key: self.name.clone(),
            component: "select".into(),
            props: json!({
                "name": self.name, "searchable": self.searchable, "options": self.options,
            }),
        }
    }
}

pub struct Toggle {
    name: String,
}
impl Toggle {
    pub fn make(name: impl Into<String>) -> Self {
        Self { name: name.into() }
    }
    pub fn node(self) -> Node {
        Node::Field {
            key: self.name.clone(),
            component: "toggle".into(),
            props: json!({ "name": self.name }),
        }
    }
}

pub struct FileUpload {
    name: String,
    accepted: Vec<String>,
}
impl FileUpload {
    pub fn make(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            accepted: vec![],
        }
    }
    pub fn accepted(mut self, types: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.accepted = types.into_iter().map(Into::into).collect();
        self
    }
    pub fn accepts(&self, mime: &str) -> bool {
        self.accepted.iter().any(|kind| kind == mime)
    }
    pub fn node(self) -> Node {
        Node::Field {
            key: self.name.clone(),
            component: "file-upload".into(),
            props: json!({
                "name": self.name, "accepted": self.accepted,
            }),
        }
    }
}

pub struct RichEditor {
    name: String,
}
impl RichEditor {
    pub fn make(name: impl Into<String>) -> Self {
        Self { name: name.into() }
    }
    pub fn node(self) -> Node {
        Node::Field {
            key: self.name.clone(),
            component: "rich-editor".into(),
            props: json!({
                "name": self.name, "profile": "tiptap",
            }),
        }
    }
}

/// Validates a string field. Returns the error message, or `None` when the value is accepted.
pub fn validate_text(value: &str, required: bool, max_length: Option<u32>) -> Option<&'static str> {
    if required && value.trim().is_empty() {
        return Some("This field is required.");
    }
    if let Some(max) = max_length {
        if value.chars().count() > max as usize {
            return Some("This field is too long.");
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use filament_schemas::Node;

    #[test]
    fn a_live_text_input_is_marked_live() {
        let node = TextInput::make("title")
            .required()
            .max_length(255)
            .live()
            .node();
        let json = serde_json::to_value(&node).unwrap();
        assert_eq!(json["props"]["live"], true);
        assert_eq!(
            validate_text("", true, None),
            Some("This field is required.")
        );
        assert_eq!(validate_text("ok", true, Some(2)), None);
        let upload = FileUpload::make("cover").accepted(["image/png"]);
        assert!(upload.accepts("image/png"));
        assert_eq!(
            RichEditor::make("body").node(),
            Node::Field {
                key: "body".into(),
                component: "rich-editor".into(),
                props: json!({ "name": "body", "profile": "tiptap" }),
            }
        );
        assert!(validate_text("too-long", false, Some(3)).is_some());
        assert_eq!(
            Toggle::make("pinned").node(),
            Node::Field {
                key: "pinned".into(),
                component: "toggle".into(),
                props: json!({ "name": "pinned" }),
            }
        );
    }
}
