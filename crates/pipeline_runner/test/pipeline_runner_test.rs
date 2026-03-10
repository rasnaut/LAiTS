use document_models::ParsedDocument;
use pipeline_runner::{
    PipelineData,
    PipelineRunContext,
    PipelineRunner,
    PipelineRunnerResult,
    PipelineStep,
};

struct CreateParsedDocumentStep;

impl PipelineStep for CreateParsedDocumentStep {
    fn step_identifier(&self) -> &'static str {
        "create_parsed_document"
    }

    fn execute(
        &self,
        _context: &PipelineRunContext,
        pipeline_data: &mut PipelineData,
    ) -> PipelineRunnerResult<()> {
        let document = ParsedDocument {
            text: "Sample resume text".to_string(),
        };

        pipeline_data.set_parsed_document(document);

        Ok(())
    }
}

struct VerifyParsedDocumentStep;

impl PipelineStep for VerifyParsedDocumentStep {
    fn step_identifier(&self) -> &'static str {
        "verify_parsed_document"
    }

    fn execute(
        &self,
        _context: &PipelineRunContext,
        pipeline_data: &mut PipelineData,
    ) -> PipelineRunnerResult<()> {
        let document = pipeline_data.require_parsed_document()?;

        assert_eq!(document.text, "Sample resume text");

        Ok(())
    }
}

#[test]
fn pipeline_runner_executes_steps_in_order() {
    let runner = PipelineRunner::new(vec![
        Box::new(CreateParsedDocumentStep),
        Box::new(VerifyParsedDocumentStep),
    ]);

    let context = PipelineRunContext::new("test_run");
    let mut pipeline_data = PipelineData::new();

    runner.run(&context, &mut pipeline_data).unwrap();
}