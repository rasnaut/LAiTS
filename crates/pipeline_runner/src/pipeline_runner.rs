use crate::{PipelineData, PipelineRunContext, PipelineRunnerResult, PipelineStep};

pub struct PipelineRunner {
    steps: Vec<Box<dyn PipelineStep>>,
}

impl PipelineRunner {
    pub fn new(steps: Vec<Box<dyn PipelineStep>>) -> Self {
        Self { steps }
    }

    pub fn run(
        &self,
        context: &PipelineRunContext,
        pipeline_data: &mut PipelineData,
    ) -> PipelineRunnerResult<()> {
        for step in &self.steps {
            step.execute(context, pipeline_data)?;
        }

        Ok(())
    }
}