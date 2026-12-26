# Darkmatter System Architecture

**Status:** Exploratory architecture  
**Last updated:** 2026-12-26

This document describes a candidate architecture and the questions that must be resolved. It is not a final technology commitment.

## 1. Architectural goals

- One coherent project model shared by tools, compiler, and agents.
- Precise, versioned language semantics.
- A compiler pipeline with stable intermediate boundaries.
- Multiple execution targets without making the language semantics target-dependent.
- Secure-by-default runtime and agent permissions.
- Reproducible builds and inspectable artifacts.
- Strong interoperability with existing ecosystems.

## 2. Logical layers

### 2.1 Project model and Blueprint
A structured description of a project: modules, targets, dependencies, capabilities, requirements, constraints, and verification expectations. It should be parseable and versioned, with clear rules for what is authoritative.

### 2.2 Core language
The language defines syntax, types, evaluation, effects, memory/resource behavior, concurrency, modules, and error handling. The language specification—not a particular compiler implementation—defines program meaning.

### 2.3 Frontend
Responsibilities:
- Lexing and parsing.
- Source locations and diagnostics.
- Name and module resolution.
- Type and effect checking.
- Contract and capability validation.
- Lowering into a typed, explicit intermediate representation.

### 2.4 Intermediate representations
Use explicit IR boundaries to separate source-language semantics from optimization and target lowering. Candidate options include a custom typed high-level IR, MLIR dialects, and LLVM IR at lower levels. The correct division of responsibility must be validated before adoption.

### 2.5 Backends and targets
Potential targets include native code, WebAssembly, and platform-specific application environments. Each backend must document supported semantics, runtime dependencies, debugging support, and limitations.

### 2.6 Runtime and SDK
Provides well-defined services for memory/resource management, concurrency, I/O, networking, storage, UI, platform APIs, and observability. Platform-specific functionality should be exposed through explicit capability boundaries.

### 2.7 Intelligence and agent interface
Agents need structured access to project state, symbols, diagnostics, tests, plans, and diffs. The interface must support least privilege, approval gates, audit trails, and deterministic operations where possible. Agents must not be treated as trusted compiler components.

### 2.8 Tooling
A CLI and eventually an IDE/studio should support project creation, formatting, building, testing, debugging, package management, documentation, and agent collaboration.

### 2.9 Package and build system
Long-term requirements include dependency resolution, lockfiles, content integrity, signing, reproducible builds, vulnerability metadata, and clear package trust policies.

## 3. Candidate compiler flow

```text
Source files + project manifest
          ↓
Lexer / parser
          ↓
AST + source map
          ↓
Module and name resolution
          ↓
Type / effect / capability analysis
          ↓
Typed high-level IR
          ↓
Optimization and lowering
          ↓
Target IR / backend
          ↓
Artifact + metadata + debug information
```

The pipeline must preserve source-level diagnostics and enough metadata for debugging, profiling, and agent explanations.

## 4. Cross-cutting requirements

### Safety
Define memory safety, data-race rules, effect boundaries, unsafe escape hatches, and FFI contracts. Avoid claiming safety based only on implementation language.

### Security
Threat-model compiler inputs, package installation, build scripts, plugins, runtime capabilities, and AI-agent actions. Prefer explicit permissions and isolation.

### Determinism and reproducibility
Pin toolchain versions, define build inputs, record dependency identities, and test reproducibility. Where nondeterminism is necessary, make it visible and bounded.

### Observability
Diagnostics should be structured and stable. Builds should emit machine-readable metadata. Runtime errors should preserve actionable source context.

### Compatibility
Define language edition/version policy, package compatibility, ABI boundaries, and deprecation policy before they become difficult to change.

## 5. Technology evaluation — not yet final

Rust, LLVM, MLIR, and WebAssembly are candidates worth evaluating, not automatic commitments. The evaluation must compare:
- Implementation complexity and long-term maintenance.
- Semantic fit and ability to express required language guarantees.
- Debugging, tooling, and ecosystem maturity.
- Cross-platform support.
- Performance and compilation latency.
- Security and supply-chain posture.
- Interoperability and migration costs.

A technology should be adopted only after a decision record explains why it fits the requirements better than alternatives.

## 6. First vertical slice

The first implementation should be intentionally small but use the chosen long-term implementation architecture:
1. Parse a minimal source file.
2. Produce useful source-located diagnostics.
3. Resolve names and check a small static type system.
4. Lower valid programs into a documented IR.
5. Execute or compile a minimal program through the chosen initial backend.
6. Test valid and invalid programs in CI.

The slice is narrow in feature scope, not disposable in architecture.

## 7. Accepted compiler foundation (ADR 0003)

The compiler and core developer tooling are implemented in Rust. Darkmatter owns its typed semantic IR, and a permanent reference interpreter executes verified IR. Code generation remains behind backend interfaces. LLVM is the leading native-backend candidate, but its integration route and version are not selected. MLIR is deferred until concrete dataflow, tensor, heterogeneous-compute, or multi-level optimization requirements justify it.

See decisions/0003-rust-compiler-core-and-semantic-ir.md, docs/TECHNOLOGY_DECISION_BRIEF.md, and docs/COMPILER_BLUEPRINT.md. This decision does not finalize source syntax, type-system details, memory model, concurrency model, ABI, or target support.
