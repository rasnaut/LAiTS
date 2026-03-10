use crate::{PipelineData, PipelineRunContext, PipelineRunnerResult};

pub trait PipelineStep {
    /// A stable step identifier used in logs and artifact filenames.
    ///
    /// Keep it readable and explicit, for example:
    /// - "read_input_text"
    /// - "parse_document_structure"
    fn step_identifier(&self) -> &'static str;

    /// Execute this step.
    ///
    /// Steps read required inputs from `pipeline_data` and write their outputs back.
    fn execute(
        &self,
        context: &PipelineRunContext,
        pipeline_data: &mut PipelineData,
    ) -> PipelineRunnerResult<()>;
}