#[derive(Debug, Clone)]
pub struct PipelineRunContext {
    pipeline_run_identifier: String,
}

impl PipelineRunContext {
    pub fn new(pipeline_run_identifier: impl Into<String>) -> Self {
        Self {
            pipeline_run_identifier: pipeline_run_identifier.into(),
        }
    }

    pub fn pipeline_run_identifier(&self) -> &str {
        &self.pipeline_run_identifier
    }
}