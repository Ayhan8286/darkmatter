# Darkmatter — Canonical AI Project Context

> Read this file before doing work. Then read `AGENTS.md`, `docs/PROJECT_STATE.md`, and `docs/AI_HANDOFF.md`. Inspect the live repository and current CI before acting.

**Repository:** https://github.com/Ayhan8286/darkmatter  
**Default branch:** `main`  
**Product:** AI-native universal software ecosystem  
**Last reviewed:** 2026-12-28  
**Current stage:** DM-LANG v0.1/v0.2 implemented and frozen; v0.3 bounded structured-data design/research  
**Canonical status:** v0.2 vertical slice is complete. v0.3 is not implemented.

---

## 1. Mission and product boundary

**Owner-approved mission (2026-12-28):** Build an open, verifiable, AI-native foundation that unifies software creation and scientific computing, accelerates the development of artificial intelligence, and expands humanity's ability to solve difficult problems.

Darkmatter aims to make application, web, backend, mobile, desktop, systems, cloud, machine learning, AI model development, and scientific computing work together through shared foundations and interoperable interfaces. A central long-term hypothesis is a compounding loop: Darkmatter improves how people develop AI; increasingly capable AI helps people research and improve Darkmatter; the improved ecosystem then makes further software and scientific work more effective. This is an ambition to validate, not a guarantee of exponential progress or autonomous self-improvement.

The ecosystem includes a structured project Blueprint, DM-LANG, compiler and execution infrastructure, runtime/SDK, AI-agent collaboration, Studio/CLI, package/build system, and staged platform integrations. These are long-term product goals; most are not implemented. See `docs/MISSION.md` for the full principles and success measures.

## 2. Non-negotiable engineering rules

- Live source, tests, accepted ADRs, normative specifications, and current CI outrank old chat history or summaries.
- Never describe a proposal, research probe, or roadmap item as implemented or approved.
- Never claim tests, benchmarks, security, compatibility, or platform support without evidence.
- Preserve frozen v0.1/v0.2 semantics and their conformance corpora.
- Do not switch core technology without evidence and a superseding ADR.
- Keep the independent verifier and permanent reference interpreter central.
- Require owner approval for the complete normative v0.3 contract before implementation.
- Explain decisions plainly; make useful progress without asking the owner to repeat known context.

## 3. Accepted architecture — ADR 0003

- Rust is the implementation language for the compiler and core developer tools (Stage 0). Rust is not the Darkmatter source language.
- DM-LANG is Darkmatter's own language with its own syntax, grammar, semantics, type system, and typed IR.
- The typed semantic IR is owned by Darkmatter.
- An independent verifier checks IR invariants before execution.
- A permanent reference interpreter executes verified IR and remains the semantic oracle for future backends.
- Code generation has a backend-neutral boundary.
- LLVM is the leading native backend candidate, but no binding/version is selected and no native backend is implemented.
- MLIR is deferred until concrete tensor/dataflow/heterogeneous-compute requirements justify it.
- Self-hosting is a future staged goal, not an implemented capability.

Do not modify accepted ADR 0003 casually. A reversal requires evidence and a new superseding ADR.

## 4. Language status

### DM-LANG v0.1 — frozen and implemented

Normative files: `spec/V0.1_LANGUAGE_SPEC.md`, `spec/V0.1_GRAMMAR.ebnf.md`, and `spec/V0.1_CONFORMANCE_MATRIX.md`.

The v0.1 subset has one `fn main() -> i64`, immutable `let`, i64 arithmetic, checked runtime behavior, and the frozen diagnostic/conformance contract. Existing CLI invocations default to v0.1. Do not change its semantics.

### DM-LANG v0.2 — frozen and implemented

Normative files: `spec/V0.2_LANGUAGE_SPEC.md`, `spec/V0.2_GRAMMAR.ebnf.md`, and `spec/V0.2_CONFORMANCE_MATRIX.md`.

v0.2 adds multiple top-level functions, typed positional parameters and direct calls, `i64` and `bool`, comparisons/equality, value-producing `if/else` expressions, recursion/mutual recursion, immutable locals, and bounded call depth. The Rust implementation includes frontend, semantic checks, typed IR, independent verifier, and reference interpreter. Select it explicitly with `--language-version 0.2`; default remains v0.1.

Frozen v0.2 resource limits include:
- Source bytes: 1,048,576
- Tokens excluding EOF: 65,536
- Parser/expression nesting: 128
- Functions: 256
- Parameters per function: 64
- Locals per function including parameters: 4,096
- Expression nodes per compilation unit: 16,384
- Diagnostics: 64 plus one `DM9001` suppression notice
- Active interpreter function frames: 256 (`DM4004` on overflow)

Do not apply these v0.2 limits to v0.1 or change them silently.

### DM-LANG v0.3 — design/research only

The owner approved the high-level bounded structured-data direction on 2026-12-28. The proposal includes:
- Records and tagged variants.
- Exhaustive `match`.
- Fixed-size arrays.
- Explicit mutable locals using `var`, with restricted assignment.
- `while` loops with deterministic execution fuel.
- Ordinary user-defined variants for success/error outcomes.

The exact semantics, grammar, layout/copy rules, numeric resource limits, fuel charge table, diagnostic codes/spans, and assignment failure order remain under review. No v0.3 implementation is authorized or present on `main`.

Design/research tracking:
- [PR #40](https://github.com/Ayhan8286/darkmatter/pull/40) — non-normative design drafts and test-only probes.
- [Issue #41](https://github.com/Ayhan8286/darkmatter/issues/41) — derive layout, storage, and deterministic fuel contracts.
- [PR #39](https://github.com/Ayhan8286/darkmatter/pull/39) — merged canonical handoff refresh.

PR #40 currently contains four isolated test-only probes: type layout/cycle checks, bounded arena/copy/fuel preflight, explicit frame lifetime/retained-slot accounting, and a unified logical resource ledger for frame slots, temporaries, and task entries. These probes are not wired into production compiler/IR/verifier/CLI/interpreter. They do not establish actual host-memory ceilings, ownership/RAII correctness, or approved language limits.

Current PR #40 head: `67cb21510f6362b1cc73b5be76a9d055dc5b84c2`. CI run [#327](https://github.com/Ayhan8286/darkmatter/actions/runs/52162119321) passed formatting, Clippy, tests, and CLI smoke checks. The research branch test totals were 162 library tests, 7 CLI tests, and 3 conformance integration tests.

## 5. Current implementation and verification

Production code on `main`:
- Rust compiler crate with no third-party dependencies and `#![forbid(unsafe_code)]`.
- v0.1 and v0.2 frontends/semantic checks.
- Darkmatter-owned typed IR and independent verifier.
- Reference interpreter and `dm check` / `dm run` CLI.
- Explicit version selection; no selector means v0.1.
- No native code generation, LLVM/MLIR integration, runtime SDK, package manager, modules, Studio, AI-agent runtime, or self-hosting.

Latest completed v0.2 main-branch CI: run [#292](https://github.com/Ayhan8286/darkmatter/actions/runs/52159449498), passing 140 library tests, 7 CLI tests, 3 conformance integration tests, formatting, Clippy with warnings denied, and CLI smoke checks on Rust 1.101.0.

Toolchain: Rust 1.101.0, pinned in `rust-toolchain.toml`.

## 6. Source-of-truth hierarchy

When facts conflict:
1. Current source code, tests, and actual CI for implemented behavior.
2. Accepted ADRs for architecture.
3. Frozen normative language specifications.
4. `docs/PROJECT_STATE.md` and `docs/AI_HANDOFF.md` for current status/next action.
5. Roadmaps and requirements.
6. Non-normative proposals and research.
7. Chat history, model memory, and assumptions.

If authoritative sources conflict, stop and reconcile the conflict explicitly.

## 7. Mandatory working procedure

Before coding:
1. Read `AGENTS.md`, this file, `docs/PROJECT_STATE.md`, and `docs/AI_HANDOFF.md`.
2. Inspect branch, recent commits, open PRs/issues, relevant source, tests, and latest CI.
3. Confirm the actual current state rather than relying on this snapshot alone.
4. Define scope and acceptance criteria.

Before finishing:
1. Run relevant format, lint, tests, and smoke checks.
2. Review changes and verify no frozen behavior changed.
3. Update project state and handoff.
4. Record evidence, links, blockers, and the next exact action.
5. Do not claim success until the tool/CI reports it.

## 8. Owner communication

The owner expects proactive, coherent engineering work and portable continuity across chats/models. Explain technical choices in plain language. Do not casually change accepted decisions or ask for context already present in the repository. Keep implemented behavior, approved direction, experiments, and future vision clearly distinct.

For the current next task, follow `docs/AI_HANDOFF.md` and issue #41.
