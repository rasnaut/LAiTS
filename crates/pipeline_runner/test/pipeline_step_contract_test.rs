use pipeline_runner::{PipelineData, PipelineRunContext, PipelineRunnerResult, PipelineStep};

struct NoOpStep;

impl PipelineStep for NoOpStep {
    fn step_identifier(&self) -> &'static str {
        "no_op_step"
    }

    fn execute(
        &self,
        _context: &PipelineRunContext,
        _pipeline_data: &mut PipelineData,
    ) -> PipelineRunnerResult<()> {
        Ok(())
    }
}

#[test]
fn pipeline_step_contract_is_easy_to_implement() {
    let context = PipelineRunContext::new("test_run");
    let mut data = PipelineData::new();

    let step = NoOpStep;
    step.execute(&context, &mut data).unwrap();
}