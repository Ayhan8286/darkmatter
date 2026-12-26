# ADR 0001: Darkmatter is an ecosystem, not only a language

- **Status:** Accepted
- **Date:** 2026-12-26

## Context

A language alone does not provide the complete developer experience required by the project vision. The intended product includes project modelling, compilation, runtime services, tooling, packages, and AI-agent collaboration.

## Decision

Darkmatter is defined as an AI-native universal software ecosystem. The language and compiler are foundational components, but not the entire product.

## Consequences

- Architecture must account for project metadata, tooling, runtime, packages, and agent interfaces.
- Components should have documented boundaries and stable contracts.
- The ecosystem will be built incrementally; this decision does not require implementing every layer in the first milestone.
