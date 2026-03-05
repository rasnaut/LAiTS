# pipeline_runner

Execution infrastructure for running a configurable processing pipeline.

This crate defines:
- How pipeline steps are executed
- How data moves between steps
- How failures are represented and reported

It is intentionally separated from concrete step implementations.
The runner defines the interfaces and the orchestration, while `pipeline_steps`
contains the actual step logic.

## Responsibility

- Define the pipeline execution model (step interface and runner behavior)
- Define the pipeline data container that carries artifacts between steps
- Provide a consistent error model for pipeline execution
- Provide the foundation for artifact persistence (later in stage 0)

## Non-goals (stage 0)

- No configuration parsing (handled by `pipeline_configuration`)
- No command line argument parsing (handled by `ats_cli`)
- No real parsing or extraction logic (handled by `pipeline_steps`)
- No asynchronous execution or concurrency (can be added later)

## Design principles

- Readability first: explicit names, minimal indirection
- Strict dependency direction: this crate depends on domain model crates only
- No "god structures" in domain crates; pipeline transport lives here

## Dependencies

This crate depends on domain model crates:

- document_models
- profile_models
- signal_models
- scoring_models

It must NOT depend on:
- pipeline_configuration
- pipeline_steps
- ats_cli

## Planned public types (stage 0)

- PipelineRunnerError
- PipelineRunnerResult<T>

Next steps (planned):
- PipelineData
- PipelineStep (trait)
- PipelineRunner
- PipelineRunContext (later)
- PipelineArtifactsStorage (later)