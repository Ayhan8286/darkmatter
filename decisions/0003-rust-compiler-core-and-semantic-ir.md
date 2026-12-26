# ADR 0003: Rust compiler core, typed semantic IR, and reference interpreter

- **Status:** Accepted
- **Date:** 2026-12-26
- **Scope:** Compiler implementation language and initial execution architecture

## Context

Darkmatter requires a long-lived compiler and core toolchain that can safely process untrusted source input, maintain complex semantic data, produce useful diagnostics, and support multiple execution backends. The project also intends to support systems, cloud, and AI/ML workloads.

The choice must balance memory safety, concurrency, portability, compiler ecosystem integration, developer tooling, and maintenance. No single backend should define Darkmatter's source-language semantics.

Comparative evidence is recorded in docs/TECHNOLOGY_DECISION_BRIEF.md.

## Decision

1. Rust is the implementation language for the compiler and core developer tooling.
2. Darkmatter owns its typed semantic IR. This is the canonical checked representation of Darkmatter program meaning and must not be replaced by backend-specific IR.
3. A reference interpreter executes verified typed IR. It is a permanent execution mode and semantic test oracle, not a throwaway prototype.
4. Code generation is isolated behind backend interfaces. LLVM is the leading native-backend candidate, but its integration route and version are not selected.
5. MLIR is deferred. Reconsider it when concrete tensor/dataflow, heterogeneous compute, or multi-level optimization requirements justify its integration and maintenance cost.

## Rationale

- Rust's ownership and type systems reduce classes of memory and concurrency errors in the compiler implementation.
- Rust provides a mature cross-platform systems and CLI toolchain.
- A project-owned typed IR preserves Darkmatter-specific semantics, diagnostics, effects, capabilities, and source metadata.
- A reference interpreter enables end-to-end execution and provides a stable oracle for future native and portable backends.
- Deferring LLVM/MLIR binding choices avoids coupling early semantic work to framework APIs before the language and IR are defined.

## Alternatives considered

### C++ for the entire compiler

**Advantages:** direct integration with LLVM and MLIR C++ APIs; mature compiler infrastructure.

**Disadvantages:** greater memory-safety burden in source-processing and semantic layers. The direct integration advantage is not essential for the first milestone because Darkmatter owns its typed IR and can isolate backend integration.

### OCaml for the compiler

**Advantages:** strong compiler-building tradition, static typing, expressive algebraic data types, mature frontend and runtime architecture.

**Disadvantages:** less direct fit for the combined systems tooling, platform integration, and LLVM/MLIR ecosystem planned for the broader project.

### LLVM IR as the only internal representation

**Advantages:** mature optimization and code-generation ecosystem.

**Disadvantages:** too low-level and backend-specific to serve as the only semantic representation for Darkmatter's source language, effects, capabilities, contracts, and diagnostics.

### MLIR as the primary IR from day one

**Advantages:** extensible multi-level representation, transformations, dataflow and heterogeneous compute support.

**Disadvantages:** adds framework and C++ integration complexity before Darkmatter has concrete operations or passes that need it.

## Consequences

- Compiler implementation code is written in Rust unless a future superseding ADR establishes a narrow, justified exception.
- Source semantics remain independent from backend-specific IR.
- The typed IR requires its own specification and verifier.
- The interpreter is tested against the language specification.
- Future backends must pass shared conformance and differential tests.
- LLVM and MLIR are not silently considered adopted by this decision.
- Major changes require a superseding ADR, evidence, and migration plan.

## Revisit conditions

Revisit only if evidence shows Rust cannot meet a critical requirement, a required framework cannot be integrated safely, measured performance or maintenance constraints cannot be addressed, or a new target materially changes requirements.

A language preference or implementation difficulty alone is not sufficient reason to reverse this decision.
