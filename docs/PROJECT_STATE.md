# Darkmatter — Project State

**Last verified:** 2026-12-26  
**Repository:** https://github.com/Ayhan8286/darkmatter  
**Default branch:** `main`  
**Current stage:** Language specification and compiler implementation  
**Implementation status:** Architecture and language specification are documented. Compiler source code has not yet been implemented or tested.

This is the canonical factual snapshot. Update it from the live repository and actual test results at every substantial milestone.

## 1. Accepted architecture

ADR 0003 accepts:
- Rust for compiler and core developer tooling.
- A Darkmatter-owned typed semantic IR.
- A permanent reference interpreter that executes verified IR.
- Backend-neutral interfaces for future code generation.
- LLVM as the leading native-backend candidate, without selecting a binding/version yet.
- MLIR deferred until concrete requirements justify it.

Authoritative records:
- `decisions/0003-rust-compiler-core-and-semantic-ir.md`
- `docs/TECHNOLOGY_DECISION_BRIEF.md`
- `docs/COMPILER_BLUEPRINT.md`

## 2. Language specification status

**Specification:** DM-LANG-0.1  
**Primary file:** `spec/V0.1_LANGUAGE_SPEC.md`  
**Grammar extract:** `spec/V0.1_GRAMMAR.ebnf.md`  
**Status:** Draft for implementation; normative for the defined v0.1 subset.

Defined subset:
- One UTF-8 source file and exactly one `fn main() -> i64`.
- ASCII identifiers, reserved keywords, decimal integer literals, whitespace, and line comments.
- Immutable local `let` bindings with inferred `i64` type.
- Integer literals, variable references, parentheses, unary negation, and `+`, `-`, `*`, `/`, `%`.
- Explicit precedence and left associativity.
- Sequential name visibility and no shadowing.
- Checked signed 64-bit arithmetic, truncating division, and defined remainder behavior.
- Compile-time/runtime diagnostic categories and source-span rules.
- Valid, invalid, and runtime-error conformance examples.

Not specified or supported in v0.1: multiple functions/modules, parameters, booleans, strings, floats, mutation, assignment, conditionals, loops, generics, heap/memory model, concurrency, async, FFI, macros, ABI, or package system.

## 3. Verified repository documents

Core context and governance:
- `README.md`
- `AI_CONTEXT.md`
- `AGENTS.md`
- `CONTRIBUTING.md`
- `SECURITY.md`

Architecture and requirements:
- `docs/ARCHITECTURE.md`
- `docs/REQUIREMENTS.md`
- `docs/TECHNOLOGY_EVALUATION.md`
- `docs/TECHNOLOGY_DECISION_BRIEF.md`
- `docs/COMPILER_BLUEPRINT.md`
- `docs/DEFINITION_OF_DONE.md`

Continuity:
- `docs/PROJECT_STATE.md`
- `docs/AI_HANDOFF.md`
- `docs/SESSION_STARTER_PROMPT.md`

Specification and decisions:
- `spec/LANGUAGE_DESIGN.md`
- `spec/V0.1_LANGUAGE_SPEC.md`
- `spec/V0.1_GRAMMAR.ebnf.md`
- `decisions/0001-ecosystem-not-just-language.md`
- `decisions/0002-technology-selection-requires-evidence.md`
- `decisions/0003-rust-compiler-core-and-semantic-ir.md`

## 4. Not yet implemented

As of this verification:
- No Rust workspace or compiler source code.
- No lexer, parser, AST, semantic checker, typed IR implementation, or IR verifier.
- No reference interpreter.
- No CLI.
- No automated conformance tests or CI workflow.
- No native or WebAssembly backend.
- No runtime/SDK, package manager, Studio, or agent runtime.

Do not claim otherwise until code exists and reproducible checks pass.

## 5. Active work and tracking

- Issue #1: compiler foundation evaluation — partially completed by ADR 0003; backend details remain deferred and should be tracked separately if needed.
- Issue #2: define first language subset and semantics — completed and closed after committing DM-LANG-0.1.
- Next engineering task: implement the Rust compiler vertical slice against DM-LANG-0.1 (Issue #3: https://github.com/Ayhan8286/darkmatter/issues/3).

## 6. Known environment limitation

The current assistant's execution container does not have `rustc` or `cargo` installed. No Rust build or test can honestly be reported from this environment. Use a Rust-enabled CI runner or developer machine to validate the first implementation. Record exact commands and outputs.

## 7. Session log

### 2026-12-26 — Compiler foundation
- Accepted Rust compiler/core, owned typed IR, and permanent reference interpreter in ADR 0003.
- Added technology comparison and compiler blueprint.

### 2026-12-26 — DM-LANG-0.1 specification
- Added normative v0.1 language subset and grammar extract.
- Defined syntax, type/name rules, checked arithmetic, diagnostics, source spans, and conformance examples.
- No compiler code or tests have yet been implemented.

## 8. Exact next action

Tracking issue: https://github.com/Ayhan8286/darkmatter/issues/3

Create the initial Rust workspace and implement the v0.1 frontend and execution path in small tested increments:
1. Source/span and diagnostic types.
2. Lexer.
3. Parser and AST.
4. Semantic validation/name resolution.
5. Typed IR and verifier.
6. Reference interpreter.
7. CLI.
8. Conformance and end-to-end tests.
9. CI on a pinned stable Rust toolchain.

Keep implementation behavior aligned with `spec/V0.1_LANGUAGE_SPEC.md`. If implementation reveals ambiguity, update the specification before coding around the ambiguity.
