# Darkmatter — Project State

**Last verified:** 2026-12-26  
**Repository:** https://github.com/Ayhan8286/darkmatter  
**Default branch:** `main`  
**Current stage:** Foundation and architecture definition  
**Implementation status:** Documentation and project governance only; no compiler/runtime implementation is present yet.

This file is a snapshot. Every substantial AI work session must update it based on actual repository inspection and test results.

## 1. Verified repository state

The repository has been created and initialized. The following foundational files have been committed:

- `README.md`
- `.gitignore`
- `AGENTS.md`
- `AI_CONTEXT.md`
- `CONTRIBUTING.md`
- `SECURITY.md`
- `docs/VISION.md`
- `docs/ARCHITECTURE.md`
- `docs/REQUIREMENTS.md`
- `docs/TECHNOLOGY_EVALUATION.md`
- `docs/DEFINITION_OF_DONE.md`
- `docs/PROJECT_STATE.md`
- `docs/AI_HANDOFF.md`
- `docs/SESSION_STARTER_PROMPT.md`
- `spec/LANGUAGE_DESIGN.md`
- `decisions/0001-ecosystem-not-just-language.md`
- `decisions/0002-technology-selection-requires-evidence.md`
- `roadmap/V0.1.md`

A first GitHub issue tracks the compiler foundation evaluation:
https://github.com/Ayhan8286/darkmatter/issues/1

## 2. Accepted project decisions

- Darkmatter is an AI-native universal software ecosystem, not just a language.
- Major technology choices require evidence and an ADR.
- Foundational technology changes must not happen casually.
- The first implementation should be a narrow vertical slice of the intended long-term architecture, not a throwaway prototype.

See `decisions/` for the authoritative records.

## 3. Not yet decided

- Compiler implementation language.
- Parser/frontend technology.
- High-level and low-level IR strategy.
- Initial backend and execution target.
- Runtime architecture.
- Memory/resource model.
- Type system details.
- Error/effect model.
- Concurrency model.
- Package format and package manager.
- AI agent protocol and permission model.
- License.

Do not describe any of these as settled.

## 4. Not yet implemented

- No lexer or parser.
- No compiler or interpreter.
- No stable language grammar.
- No type checker.
- No IR implementation.
- No runtime or SDK.
- No CLI.
- No package manager.
- No AI-agent runtime.
- No CI/conformance suite yet.

These are planned capabilities, not current features.

## 5. Current active work

**Primary task:** Evaluate and decide the compiler implementation foundation.

Tracking issue:
https://github.com/Ayhan8286/darkmatter/issues/1

Required outputs:
- Requirements and hard constraints.
- Credible candidate comparison.
- Evidence from primary sources and reproducible experiments where useful.
- Decision on implementation language, IR boundaries, and initial backend.
- ADRs recording selected options, trade-offs, rejected alternatives, and revisit conditions.

## 6. Immediate next actions

1. Inspect the current repository and issue #1.
2. Review requirements and technology evaluation criteria.
3. Conduct focused research on compiler implementation language and IR/backend options.
4. Compare candidates with documented evidence.
5. Make recommendations and record accepted choices in ADRs.
6. Only then begin the production compiler's first vertical slice.

## 7. Session update log

### 2026-12-26 — Context portability foundation
- Added repository-wide AI contributor instructions.
- Added canonical AI context snapshot.
- Added verified project state and handoff documents.
- Added a copy/paste session starter prompt.
- Added contribution, security, requirements, and technology evaluation documentation.
- Opened issue #1 for compiler foundation evaluation.

No compiler code was implemented in this session.

## 8. Compiler foundation decision — 2026-12-26

ADR 0003 accepted Rust for compiler and core developer tooling, a Darkmatter-owned typed semantic IR, and a permanent reference interpreter for verified IR. Backend abstraction preserves future native/portable targets. LLVM remains the leading native-backend candidate, not yet integrated or version-pinned. MLIR is deferred until concrete advanced dataflow/tensor/heterogeneous-compute needs justify it.

New documents: docs/TECHNOLOGY_DECISION_BRIEF.md, docs/COMPILER_BLUEPRINT.md, and decisions/0003-rust-compiler-core-and-semantic-ir.md.

No compiler source code has been implemented yet. The next task is to define a minimal language semantics/grammar slice and then implement the Rust workspace's first end-to-end compiler/interpreter path.
