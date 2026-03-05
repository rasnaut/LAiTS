use serde::{Deserialize, Serialize};

/// Scoring output and explanation.
/// Stage 0 placeholder type.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScoringResult {
    pub items: Vec<ScoringItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScoringItem {
    pub dimension: String,
    pub score_value: f32,
    pub explanation: String,
}