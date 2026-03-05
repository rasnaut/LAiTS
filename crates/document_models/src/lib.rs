use serde::{Deserialize, Serialize};

/// A parsed input document.
/// Stage 0 placeholder type: content and structure will be added later.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsedDocument {
    pub text: String,
}