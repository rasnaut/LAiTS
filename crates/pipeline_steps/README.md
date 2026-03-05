# pipeline_steps

Concrete pipeline step implementations.

This crate contains the step logic for stage 0:
- Reading plain text input files
- Converting text into `ParsedDocument`
- Placeholder steps for profile building, signal detection, scoring, and explanation

The execution model (how steps are run, error strategy, artifact persistence)
is defined in `pipeline_runner`.

## Responsibility

- Implement concrete pipeline steps for stage 0
- Convert between domain models using explicit transformation logic
- Keep step code readable and testable

## Non-goals (stage 0)

- No real PDF or DOCX parsing
- No machine learning
- No ONNX or model packs
- No complex NLP
- No UI

## Design principles

- Steps should be small and focused
- Each step should have clearly defined input requirements and output guarantees
- Steps should prefer clear data transformation over clever abstractions

## Dependencies

This crate depends on:
- pipeline_runner (for step interfaces and errors)
- document_models
- profile_models
- signal_models
- scoring_models

It must NOT depend on:
- ats_cli

It should not perform:
- CLI argument parsing
- global process configuration

## Planned step set (stage 0)

- ReadInputTextStep
- ParseDocumentStructureStep
- BuildCandidateProfileStep (placeholder)
- DetectSignalsStep (placeholder)
- CalculateScoreStep (placeholder)
- GenerateExplanationStep (placeholder)

## Testing

This crate will have:
- Unit tests for individual steps (as needed)
- A simple smoke test pipeline (usually in runner or a dedicated integration test)