# Module overview

This repository is a privacy-first, fully on-prem pipeline-based ATS foundation.
Stage 0 focuses on architecture and clean contracts only:
- no PDF or DOCX parsing
- no machine learning
- no user interface
- input is a plain text file

The codebase is organized as a Rust workspace with small, explicit crates.
The primary goal is readability and long-term maintainability.

---

## Guiding rules

### Readability is a hard requirement
- Do not use abbreviations in public type names, module names, or public fields.
- Prefer explicit names even if they take more space.
- Avoid clever code when a straightforward version is available.

### No "god structures" in domain crates
Domain model crates are focused on data representation and serialization.
Pipeline transport types live in the pipeline runner crate.

### Strict dependency direction
Dependencies must follow the defined layers. Cycles are not allowed.

---

## Layers and dependency direction

The workspace uses four conceptual layers.

### Layer 1: domain model crates (lowest layer)
These crates define serializable data structures.
They must be independent from pipeline execution and configuration.

Crates:
- `document_models` (parsed document structure)
- `profile_models` (candidate profile representation)
- `signal_models` (detected signals and evidence locations)
- `scoring_models` (scoring results and explanations)

Rules:
- Allowed external dependencies: `serde` (derive)
- Forbidden dependencies: pipeline runner, configuration, steps, CLI

### Layer 2: pipeline infrastructure
These crates define how the pipeline works and how it is configured.

Crates:
- `pipeline_runner` (execution model, pipeline data transport, execution errors)
- `pipeline_configuration` (YAML configuration parsing and validation)

Rules:
- `pipeline_runner` may depend on domain model crates.
- `pipeline_configuration` must not depend on runner, steps, or CLI.
- No crate in this layer depends on `ats_cli`.

### Layer 3: step implementations
This crate contains actual pipeline steps.

Crates:
- `pipeline_steps`

Rules:
- Depends on `pipeline_runner` and domain model crates.
- Must not depend on `ats_cli`.

### Layer 4: command line interface (highest layer)
This crate is the only user-facing part in stage 0.

Crates:
- `ats_cli`

Rules:
- May depend on runner, configuration, and steps.
- No crate may depend on `ats_cli`.

---

## Dependency graph (simplified)

Domain models:
- document_models
- profile_models
- signal_models
- scoring_models

Pipeline infrastructure:
- pipeline_runner -> domain model crates
- pipeline_configuration -> (independent)

Step implementations:
- pipeline_steps -> pipeline_runner + domain model crates

Command line interface:
- ats_cli -> pipeline_configuration + pipeline_runner + pipeline_steps

---

## What each crate contains

### `document_models`
- Types representing a parsed input document: pages, blocks, text spans, metadata.
- Must remain independent from pipeline execution.

### `profile_models`
- Types representing a candidate profile derived from a document.
- Stage 0 uses placeholder structure with room for future extension.

### `signal_models`
- Types representing detected signals and explicit evidence locations in a document.
- Evidence is designed for explainability.

### `scoring_models`
- Types representing scoring results and explanation items.
- Scoring logic is not implemented in stage 0; models are placeholders.

### `pipeline_runner`
- Pipeline execution interfaces (step contract and runner behavior).
- Pipeline data container that carries results between steps.
- Error types for pipeline execution.
- Later: artifact persistence.

### `pipeline_configuration`
- YAML configuration structures (pipeline and job placeholders).
- Validation logic and configuration errors.

### `pipeline_steps`
- Concrete step implementations for stage 0:
  - read plain text input
  - convert text to a document model
  - placeholder extraction, scoring, and explanation steps
- Step implementations must be small and readable.

### `ats_cli`
- `ats` command line tool.
- Stage 0 command: `ats run ...`
- Responsible for wiring configuration + runner + steps.

---

## Repository entry points

If you are new to the codebase, start here:

1. `docs/module_overview.md` (this file)
2. `README.md` (project overview and goals)
3. `crates/*/README.md` (responsibility and rules for each crate)
4. `crates/pipeline_runner` (execution model)
5. `crates/pipeline_steps` (what the pipeline actually does)

---

## Stage 0 scope and current status

Stage 0 is focused on:
- workspace structure
- readable domain model contracts
- pipeline runner skeleton
- YAML configuration format
- CLI to run the pipeline
- JSON artifacts after each step

For current progress and next tasks, see `docs/development_stages.md` (planned).