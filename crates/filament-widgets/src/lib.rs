use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Stat {
    pub label: String,
    pub value: String,
    pub description: Option<String>,
}

impl Stat {
    pub fn make(label: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            value: value.into(),
            description: None,
        }
    }
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_stat_has_a_label_and_a_value() {
        let stat = Stat::make("Users", "12");
        assert_eq!(stat.value, "12");
    }
}
