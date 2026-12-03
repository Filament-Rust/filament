//! Actions and the modal they may open.
use filament_schemas::{Node, Schema};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Action {
    pub name: String,
    pub requires_confirmation: bool,
}

impl Action {
    pub fn make(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            requires_confirmation: false,
        }
    }
    pub fn requires_confirmation(mut self) -> Self {
        self.requires_confirmation = true;
        self
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum ActionResult {
    Done { message: String },
    Modal { title: String, schema: Vec<Node> },
}

pub fn run_action(action: &Action, confirmed: bool, modal: Option<Schema>) -> ActionResult {
    if action.requires_confirmation && !confirmed {
        return ActionResult::Modal {
            title: format!("Confirm {}", action.name),
            schema: modal
                .map(|schema| schema.nodes().to_vec())
                .unwrap_or_default(),
        };
    }
    ActionResult::Done {
        message: format!("{} completed", action.name),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn an_unconfirmed_action_opens_a_modal() {
        let action = Action::make("delete").requires_confirmation();
        assert!(matches!(
            run_action(&action, false, None),
            ActionResult::Modal { .. }
        ));
        assert!(matches!(
            run_action(&action, true, None),
            ActionResult::Done { .. }
        ));
    }
}
