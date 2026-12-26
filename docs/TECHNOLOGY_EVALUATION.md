# Core Technology Evaluation

**Status:** Evaluation plan; no technology selected  
**Last updated:** 2026-12-26

## Purpose

Choose foundational technologies based on Darkmatter's requirements, not familiarity or popularity. This document defines how candidates will be compared. It does not preselect a winner.

## 1. Decisions to make

1. Implementation language for compiler, CLI, and core tooling.
2. Frontend/parser strategy.
3. Intermediate representation strategy.
4. Native compilation backend.
5. Portable/sandboxed target strategy.
6. Runtime and memory model.
7. Agent integration and tool protocol.
8. Build, test, and package infrastructure.

## 2. Evaluation method

For each decision:
1. Write down the requirements and hard constraints.
2. Identify at least three credible options where practical.
3. Read primary documentation and inspect real production use.
4. Build a bounded experiment only when it answers a concrete uncertainty.
5. Compare implementation effort, semantics, performance, portability, security, debugging, ecosystem health, and long-term maintenance.
6. Record the decision, rejected alternatives, risks, and revisit conditions in an ADR.

A benchmark must include its source, hardware, toolchain version, commands, and raw results. A toy benchmark is not evidence of production performance.

## 3. Candidate dimensions

### Compiler implementation language
Evaluate:
- Memory and concurrency safety.
- Control over allocation and runtime behavior.
- Cross-compilation and target support.
- Parser, diagnostics, testing, and tooling ecosystem.
- FFI and integration with compiler frameworks.
- Compile times and contributor learning curve.
- Long-term maintenance and hiring/contributor availability.

Candidate families to investigate include Rust, C++, and languages with strong compiler implementation traditions such as OCaml. This is an investigation list, not a shortlist ranking.

### Intermediate representation
Evaluate:
- Ability to express high-level language semantics before lowering.
- Verifier and transformation infrastructure.
- Multiple lowering paths and target backends.
- Debug information and source mapping.
- Optimization support.
- Stability and cost of adopting framework-specific abstractions.

Candidates include a purpose-built typed IR, MLIR, and LLVM IR at appropriate layers. They are not necessarily mutually exclusive.

### Backends and execution targets
Evaluate native compilation, WebAssembly, and interpreter/VM approaches against:
- Initial implementation cost.
- Runtime and sandbox guarantees.
- Debugging and profiling.
- Platform coverage.
- FFI and existing ecosystem integration.
- Performance and deployment constraints.

### Runtime and memory model
This decision must follow language semantics, not dictate them accidentally. Evaluate ownership/borrowing, tracing garbage collection, reference counting, region-based approaches, and combinations against ergonomics, predictability, safety, concurrency, and FFI.

## 4. Scoring rubric

Score each candidate from 1 (poor) to 5 (excellent), and attach evidence to every score.

| Criterion | Weight |
|---|---:|
| Semantic and architectural fit | 20% |
| Safety and security | 15% |
| Portability and target reach | 15% |
| Tooling and debugging | 10% |
| Performance potential and control | 10% |
| Ecosystem maturity | 10% |
| Maintainability and contributor accessibility | 10% |
| Interoperability | 5% |
| Long-term migration cost | 5% |

A weighted score informs discussion; it does not replace engineering judgment. A candidate that fails a hard requirement is disqualified regardless of its total score.

## 5. Evidence quality

Prefer:
1. Official specifications and primary documentation.
2. Reproducible measurements and source code.
3. Maintainer documentation and issue histories.
4. Independent technical evaluations.
5. Anecdotal reports only as leads for further investigation.

Separate verified facts, measured results, assumptions, and opinions.

## 6. Required output for each decision

Every technology decision should produce:
- Requirements and hard constraints.
- Candidates considered.
- Evidence and experiment results.
- Weighted comparison with explanations.
- Selected option and why.
- Rejected alternatives and trade-offs.
- Risks and mitigation.
- Conditions that would justify revisiting the decision.

## 7. Current status

No compiler implementation language, IR framework, backend, or runtime strategy is accepted yet. The next step is a focused technical study followed by ADRs—not starting implementation on an arbitrary stack.

## 8. Evaluation outcome: compiler core

The initial comparison and accepted recommendation are documented in docs/TECHNOLOGY_DECISION_BRIEF.md and decisions/0003-rust-compiler-core-and-semantic-ir.md.

Accepted: Rust for compiler and core tooling; Darkmatter-owned typed semantic IR; permanent reference interpreter for verified IR.

Deferred: LLVM binding/version, native backend implementation, MLIR adoption, and WebAssembly backend/runtime details. Do not reopen accepted decisions without new evidence and a superseding ADR.
