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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ChartKind {
    Bar,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ChartPoint {
    pub label: String,
    pub value: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Chart {
    pub label: String,
    pub kind: ChartKind,
    pub points: Vec<ChartPoint>,
}

impl Chart {
    pub fn bar(label: impl Into<String>, points: Vec<ChartPoint>) -> Self {
        Self {
            label: label.into(),
            kind: ChartKind::Bar,
            points,
        }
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

    #[test]
    fn a_bar_chart_keeps_its_points() {
        let chart = Chart::bar(
            "Notes by owner",
            vec![ChartPoint {
                label: "Taylor".into(),
                value: 2,
            }],
        );
        assert_eq!(chart.kind, ChartKind::Bar);
        assert_eq!(chart.points[0].value, 2);
    }
}
