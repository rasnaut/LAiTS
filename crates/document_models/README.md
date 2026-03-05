# document_models

Domain models that represent a parsed input document.

This crate contains types that describe the structure of a document after it was read from an input source
(for stage 0 this source is a plain text file, later it can be PDF, DOCX, etc.).

The crate is intentionally independent:
- It must not depend on pipeline execution code
- It must not depend on configuration parsing
- It must not depend on the command line interface

## Responsibility

- Represent document structure: pages, blocks, and text spans
- Provide metadata about the input source
- Provide stable, serializable types for pipeline artifacts

## Non-goals (stage 0)

- No real PDF or DOCX parsing
- No machine learning
- No layout geometry (coordinates can appear later as optional fields)

## Public API principles

- Prefer explicit, readable names over abbreviations
- Keep types small and focused, avoid "everything in one struct"
- Prefer transparent, stable serialization with serde

## Suggested core types (planned)

- ParsedDocument
- DocumentIdentifier
- DocumentSource
- DocumentMetadata
- DocumentPage
- DocumentBlock
- TextSpan (or TextFragment)

## Serialization

All public data structures must support serde serialization and deserialization.
This is required to store pipeline artifacts as JSON.

## Dependencies

Allowed dependencies:
- serde (derive)

Forbidden dependencies:
- pipeline runner
- configuration loader
- command line interface
- file system access