# scoring_models

Domain models for scoring results and explanations.

Scoring is separated from signal detection:
- signals describe "what was found"
- scoring describes "how it affects evaluation"

This crate is intentionally independent:
- It must not depend on pipeline execution code
- It must not depend on configuration parsing
- It must not depend on the command line interface

## Responsibility

- Represent scoring outcomes in a stable, serializable form
- Represent explanation items and references to evidence locations
- Support multiple scoring dimensions (for example "skills match" or "completeness")

## Non-goals (stage 0)

- No real scoring models
- No machine learning scoring
- No external ranking algorithms

## Public API principles

- Explicit names, no abbreviations in public API
- Explanations must be first-class: every score can have explanation items
- Keep models small and composable

## Suggested core types (planned)

- ScoringResult
- ScoringDimension
- ScoreValue
- ScoreExplanation
- ExplanationItem

Explanation items will reference evidence locations defined in signal_models.

## Serialization

All public data structures must support serde serialization and deserialization.

## Dependencies

Allowed dependencies:
- serde (derive)

Forbidden dependencies:
- pipeline runner
- configuration loader
- command line interface
- file system access