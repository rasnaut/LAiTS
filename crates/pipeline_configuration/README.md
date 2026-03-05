# pipeline_configuration

Loading and validating pipeline configuration files.

This crate defines:
- The YAML structure used to describe a pipeline
- The YAML structure used to describe a job description (stage 0 placeholder)
- Configuration validation errors

## Responsibility

- Parse YAML configuration files into typed Rust structures
- Validate configuration constraints (for example unknown steps)
- Provide clear, user-friendly configuration errors

## Non-goals (stage 0)

- No pipeline execution (handled by `pipeline_runner`)
- No step implementations (handled by `pipeline_steps`)
- No command line handling (handled by `ats_cli`)
- No model packs or ONNX integration (future stages)

## Design principles

- Configuration types should be explicit and readable
- Validation should fail fast and provide actionable messages
- Configuration is treated as an input contract, not as a dumping ground for state

## Dependencies

Allowed dependencies (stage 0):
- serde (derive)
- serde_yaml
- thiserror

This crate must NOT depend on:
- pipeline_runner
- pipeline_steps
- ats_cli

## Planned public types (stage 0)

- PipelineConfigurationError
- PipelineConfigurationResult<T>

Next steps (planned):
- PipelineConfiguration
- PipelineStepConfiguration
- JobConfiguration (placeholder)