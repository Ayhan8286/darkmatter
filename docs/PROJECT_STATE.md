# Darkmatter — Current Project State

**Last verified:** 2026-12-28  
**Repository:** https://github.com/Ayhan8286/darkmatter  
**Default branch:** `main`  
**Current stage:** v0.1/v0.2 language/compiler foundation complete; v0.3 bounded structured-data design and resource-model research  
**Implementation status:** v0.1 and v0.2 are implemented and frozen. The Rust-hosted compiler includes frontend, semantic analysis, Darkmatter-owned typed IR, independent verifier, reference interpreter, and CLI. v0.3 is not implemented; its exact contract remains a design/research task.

> This file is the concise current snapshot. The previous chronological state log is preserved in [PROJECT_HISTORY.md](PROJECT_HISTORY.md). Update this file and the AI handoff after every substantial milestone.

## 1. Current truth at a glance

The long-term mission and compounding development-loop hypothesis are documented in [MISSION.md](MISSION.md). This is strategic direction, not a claim that AI/ML infrastructure or the full ecosystem is implemented.

| Area | Current status |
|---|---|
| Darkmatter product | Owner-approved mission: open, verifiable, AI-native foundation unifying software creation and scientific computing to accelerate AI development and help solve difficult problems |
| DM-LANG v0.1 | Implemented, conformance-audited, frozen |
| DM-LANG v0.2 | Implemented, conformance-audited, frozen |
| Rust compiler/core tools | Implemented foundation; Rust is Stage 0, not the DM-LANG source language |
| Typed IR + independent verifier | Implemented for v0.1/v0.2 |
| Reference interpreter | Implemented; executes verified IR |
| CLI | `check` and `run`; defaults to v0.1, explicit v0.2 selector |
| Native code generation | Not implemented |
| LLVM / MLIR | LLVM candidate only; no binding/version selected. MLIR deferred |
| v0.3 | High-level direction approved; exact semantics/resource contract under research; no implementation |
| Self-hosting | Future goal; not implemented |
| AI agent runtime, Studio, SDK, package/build system | Vision/roadmap; not implemented |

## 2. Accepted architecture

ADR 0003 remains accepted and unchanged:
- Rust for compiler and core developer tooling (Stage 0).
- Darkmatter-owned typed semantic IR.
- Independent verifier before execution.
- Permanent reference interpreter over verified IR.
- Backend-neutral code-generation boundary.
- LLVM leading native-backend candidate only; no binding/version selected.
- MLIR deferred until concrete requirements justify it.

A reversal requires evidence and a new superseding ADR. Do not confuse Rust host implementation with the Darkmatter language.

## 3. Frozen language contracts

### v0.1

Normative files:
- `spec/V0.1_LANGUAGE_SPEC.md`
- `spec/V0.1_GRAMMAR.ebnf.md`
- `spec/V0.1_CONFORMANCE_MATRIX.md`

Single `fn main() -> i64`, immutable `let`, i64 arithmetic, checked runtime semantics. Existing CLI invocations default to v0.1. Do not change its observable behavior.

### v0.2

Normative files:
- `spec/V0.2_LANGUAGE_SPEC.md`
- `spec/V0.2_GRAMMAR.ebnf.md`
- `spec/V0.2_CONFORMANCE_MATRIX.md`

Multiple functions, typed parameters/direct calls, i64/bool, comparisons/equality, conditional expressions, recursion/mutual recursion, immutable locals, bounded call depth.

Frozen v0.2 resource limits (from `src/v02.rs` and the normative spec):
- Source: 1,048,576 bytes.
- Tokens excluding EOF: 65,536.
- Parser/expression nesting: 128.
- Functions: 256.
- Parameters/function: 64.
- Locals/function including parameters: 4,096.
- Expression nodes/compilation unit: 16,384.
- Diagnostics: 64 plus `DM9001`.
- Active function frames: 256 (`DM4004` on overflow).

Do not silently change either frozen version or conflate v0.1 and v0.2 resource limits.

## 4. v0.2 completion evidence

Issue #15 is closed. The complete normative v0.2 conformance matrix has no remaining Gap or Partially covered rows. Emitted diagnostic code/phase/primary-span families, resource limits, parser/verifier boundaries, evaluation order, runtime semantics, and v0.1 compatibility are covered.

Latest completed main-branch CI: run #292 passed:
- 140 library tests.
- 7 CLI tests.
- 3 conformance integration tests.
- Formatting.
- Clippy with warnings denied.
- CLI smoke checks.
- Rust 1.101.0.

## 5. v0.3 approved direction vs. unresolved contract

Owner approved the high-level bounded structured-data direction on 2026-12-28:
- Records.
- Tagged variants.
- Exhaustive `match`.
- Fixed-size arrays.
- Explicit `var` locals and restricted assignment.
- `while` loops with deterministic fuel.
- Ordinary user-defined success/error variants.

This is approval of direction only—not approval of every exact semantic rule, numeric limit, or implementation. The normative specification is not frozen and no v0.3 implementation is authorized.

Open review gates:
- Deterministic type/field/case/array layout and checked size arithmetic.
- Exact compile-time and runtime limits.
- Value-copy semantics and simultaneous live storage accounting.
- Scoped temporary lifetime/ownership and task/frame stack accounting.
- Deterministic fuel charge table, defaults, and exhaustion behavior.
- Assignment evaluation order, failure precedence, and mutation atomicity.
- Diagnostic codes, phases, spans, and exact boundary tests.
- Independent verifier recomputation and bounded execution-machine design.

## 6. Active design work

- [PR #40](https://github.com/Ayhan8286/darkmatter/pull/40): open design/research PR, not implementation. Contains review drafts and isolated test-only probes.
- [Issue #41](https://github.com/Ayhan8286/darkmatter/issues/41): derive aggregate layout, storage budgets, and deterministic fuel.
- [PR #39](https://github.com/Ayhan8286/darkmatter/pull/39): merged canonical handoff refresh.

PR #40 current head: `67cb21510f6362b1cc73b5be76a9d055dc5b84c2`. Latest head CI [run #327](https://github.com/Ayhan8286/darkmatter/actions/runs/52162119321) passed formatting, Clippy, tests, and CLI smoke checks. It reports 162 library tests, 7 CLI tests, and 3 conformance integration tests.

Test-only research probes on PR #40:
1. `src/v03_layout_probe.rs`: checked type graph layout, cycle rejection, depth/size boundaries.
2. `src/v03_arena_probe.rs`: bounded slot allocation, snapshot copy, preflight fuel/storage atomicity.
3. `src/v03_frame_probe.rs`: explicit frame lifetime and retained aggregate-slot accounting.
4. `src/v03_budget_probe.rs`: logical unified ledger for frame slots, temporary slots, and interpreter task entries; category/combined caps and atomic reserve/release checks.

These are isolated under `#[cfg(test)]`; not connected to production compiler, typed IR, verifier, CLI, or interpreter. They do not model complete ownership-token/RAII behavior, actual process-memory ceilings, or establish language limits. The current research CI validates these probes only.

## 7. Constraints and explicit non-goals for this milestone

- Keep v0.1/v0.2 frozen.
- Preserve ADR 0003.
- No v0.3 production feature implementation until complete normative spec is reviewed and approved and a separate implementation issue is opened.
- No LLVM/MLIR selection, native code generation, or self-hosting as part of issue #41.
- Dynamic allocation, strings/bytes, references/aliasing, recursive by-value aggregates, modules, host APIs, exceptions, implicit error propagation, generics, and concurrency remain deferred.

## 8. Exact next action

Continue issue #41 with a standalone explicit execution-machine prototype that models:
- Frame descriptors and bounded frame stack.
- Task entries and bounded task stack.
- Temporary aggregate scopes with scoped lifetime/release.
- Shared accounting across simultaneously live frame slots and temporary slots.
- Failure atomicity on failed reservations, runtime errors, and early exits.

Then measure actual Rust host object/allocation sizes separately from logical Darkmatter slot budgets. Do not convert logical slots into byte limits by assumption. Add adversarial tests for nested scopes, recursive frames retaining aggregates, repeated copies, nested loops, task-stack limits, and release on all exit paths.

After that, derive deterministic fuel costs and exact boundary tests. Update issue #41, PR #40, and the review drafts as evidence accumulates. Do not freeze the normative spec or start v0.3 implementation until the owner reviews and approves the complete contract.
