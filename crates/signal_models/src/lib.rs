use serde::{Deserialize, Serialize};

/// A collection of detected signals.
/// Stage 0 placeholder type.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetectedSignals {
    pub signals: Vec<DetectedSignal>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetectedSignal {
    pub kind: String,
    pub value: String,
}