use serde::{Deserialize, Serialize};

/// A candidate profile derived from a parsed document.
/// Stage 0 placeholder type.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CandidateProfile {
    pub sections: Vec<CandidateProfileSection>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CandidateProfileSection {
    pub title: String,
    pub content: String,
}