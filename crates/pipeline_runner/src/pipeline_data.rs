use document_models::ParsedDocument;
use profile_models::CandidateProfile;
use signal_models::DetectedSignals;
use scoring_models::ScoringResult;

use crate::PipelineRunnerError;
use crate::PipelineRunnerResult;

pub struct PipelineData {
    pub parsed_document: Option<ParsedDocument>,
    pub candidate_profile: Option<CandidateProfile>,
    pub detected_signals: Option<DetectedSignals>,
    pub scoring_result: Option<ScoringResult>,
}

impl PipelineData {
    pub fn new() -> Self {
        Self {
            parsed_document: None,
            candidate_profile: None,
            detected_signals: None,
            scoring_result: None,
        }
    }

    pub fn set_parsed_document(&mut self, document: ParsedDocument) {
        self.parsed_document = Some(document);
    }

    pub fn require_parsed_document(&self) -> PipelineRunnerResult<&ParsedDocument> {
        self.parsed_document
            .as_ref()
            .ok_or_else(|| PipelineRunnerError::missing_required_value("parsed_document"))
    }

    pub fn set_candidate_profile(&mut self, profile: CandidateProfile) {
        self.candidate_profile = Some(profile);
    }

    pub fn require_candidate_profile(&self) -> PipelineRunnerResult<&CandidateProfile> {
        self.candidate_profile
            .as_ref()
            .ok_or_else(|| PipelineRunnerError::missing_required_value("candidate_profile"))
    }

    pub fn set_detected_signals(&mut self, signals: DetectedSignals) {
        self.detected_signals = Some(signals);
    }

    pub fn require_detected_signals(&self) -> PipelineRunnerResult<&DetectedSignals> {
        self.detected_signals
            .as_ref()
            .ok_or_else(|| PipelineRunnerError::missing_required_value("detected_signals"))
    }

    pub fn set_scoring_result(&mut self, result: ScoringResult) {
        self.scoring_result = Some(result);
    }

    pub fn require_scoring_result(&self) -> PipelineRunnerResult<&ScoringResult> {
        self.scoring_result
            .as_ref()
            .ok_or_else(|| PipelineRunnerError::missing_required_value("scoring_result"))
    }
}