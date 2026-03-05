# profile_models

Domain models that represent a candidate profile derived from a document.

A candidate profile is a structured view of the document content:
sections such as summary, experience, education, and skills.

The crate is intentionally independent:
- It must not depend on pipeline execution code
- It must not depend on configuration parsing
- It must not depend on the command line interface

## Responsibility

- Represent profile sections in a stable, serializable form
- Allow gradual evolution from a placeholder structure to a rich schema
- Support linking profile data back to evidence in the source document

## Non-goals (stage 0)

- No advanced parsing heuristics
- No normalization to external taxonomies
- No machine learning

## Public API principles

- Use explicit names, no abbreviations in public types
- Prefer enums for closed sets (for example section kinds)
- Keep the model extensible without breaking changes

## Suggested core types (planned)

- CandidateProfile
- CandidateProfileSection
- CandidateProfileSectionKind

Evidence linking will be represented by a dedicated "evidence location" type
defined in signal_models (or a shared evidence type if we decide later).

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