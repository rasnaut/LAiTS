# signal_models

Domain models for detected signals and their evidence.

A "signal" is any detected feature that can later influence scoring:
for example email presence, specific keywords, or structured facts.

Signals must be explainable:
every signal can reference evidence locations in the document.

The crate is intentionally independent:
- It must not depend on pipeline execution code
- It must not depend on configuration parsing
- It must not depend on the command line interface

## Responsibility

- Represent detected signals
- Represent evidence locations that point to the source document text
- Provide a stable foundation for explainability

## Non-goals (stage 0)

- No sophisticated extraction
- No taxonomy integration
- No model packs, no ONNX

## Public API principles

- Clear names, no abbreviations in public API
- Evidence must be explicit: document identifier, page index, block identifier, text span range
- Signals must be stable enough for JSON artifacts

## Suggested core types (planned)

- DetectedSignals
- DetectedSignal
- SignalKind
- EvidenceLocation

## EvidenceLocation (concept)

EvidenceLocation should be able to reference where a statement came from in the source:
- document identifier
- page index
- block identifier
- text span range within the block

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