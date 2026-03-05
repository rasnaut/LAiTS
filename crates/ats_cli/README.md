# ats_cli

Command line interface for running the local ATS pipeline.

This crate provides:
- The `ats` executable
- Commands for running the pipeline on input samples
- Writing pipeline artifacts to an output directory

Stage 0 focuses on a single primary command:

- `ats run --pipeline pipeline.yaml --input ./samples/resume.txt --job job.yaml --out ./out/`

## Responsibility

- Parse command line arguments
- Load pipeline and job configuration
- Invoke the pipeline runner with configured steps
- Report results and errors to the user in a clear way

## Non-goals (stage 0)

- No graphical user interface
- No background services
- No web server
- No database integration
- No authentication

## Design principles

- Clear, predictable command behavior
- Helpful error messages
- Minimal side effects outside the specified output directory

## Dependencies

This crate depends on:
- pipeline_configuration
- pipeline_runner
- pipeline_steps

It may also depend on:
- clap (for argument parsing)
- tracing (for logs)
- standard file system functionality

No other crate in the workspace should depend on this crate.