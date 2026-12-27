# Darkmatter — AI Session Handoff

**Last updated:** 2026-12-28  
**Current stage:** v0.1/v0.2 compiler foundation complete and frozen; v0.3 resource-model design/research  
**Active work:** Issue #41 — derive aggregate layout, storage budgets, and deterministic fuel  
**Design PR:** https://github.com/Ayhan8286/darkmatter/pull/40  
**Canonical repository:** https://github.com/Ayhan8286/darkmatter

This handoff is intended to let a new chat, AI model, or contributor continue without relying on hidden conversation history. Always inspect live GitHub state before acting.

## 1. Read first

1. `AI_CONTEXT.md`
2. `AGENTS.md`
3. `docs/PROJECT_STATE.md`
4. This handoff
5. `decisions/0003-rust-compiler-core-and-semantic-ir.md`
6. `spec/V0.1_LANGUAGE_SPEC.md` and `spec/V0.2_LANGUAGE_SPEC.md`
7. Relevant v0.3 design/research documents on PR #40

## 2. Project identity and accepted architecture

Darkmatter's owner-approved mission (2026-12-28) is to build an open, verifiable, AI-native foundation that unifies software creation and scientific computing, accelerates AI development, and expands humanity's ability to solve difficult problems. The long-term ambition includes a compounding loop: Darkmatter helps people build better AI systems, and increasingly capable AI systems help people improve Darkmatter. Treat this as a hypothesis to validate with measurable results, not a guarantee of exponential progress.

The ecosystem aims to unify application/web/backend/mobile/desktop/systems/cloud development, machine learning, AI model development, and scientific computing through shared foundations and interoperability. See `docs/MISSION.md` for principles and success measures. This broad mission does not change accepted architecture or current implementation scope.

Darkmatter is an AI-native universal software ecosystem. DM-LANG and its compiler are foundational, not the whole product.

ADR 0003 remains accepted:
- Rust compiler/core tools as Stage 0.
- Darkmatter-owned typed semantic IR.
- Independent IR verifier.
- Permanent reference interpreter executing verified IR.
- Backend-neutral future code-generation boundary.
- LLVM candidate only; no binding/version selected.
- MLIR deferred until concrete requirements justify it.

Rust is not the Darkmatter source language. DM-LANG has its own syntax, semantics, type system, and IR. Self-hosting is a future goal, not an existing capability.

## 3. Implemented and frozen baseline

- v0.1 is implemented and frozen. Existing CLI invocations default to v0.1.
- v0.2 is implemented and frozen. Select it with `--language-version 0.2`.
- Both have normative specs, grammar extracts, conformance matrices, compiler frontend, typed IR, independent verifier, and reference-interpreter execution.
- v0.2 adds multiple functions, typed parameters/direct calls, i64/bool, comparisons/equality, conditional expressions, recursion/mutual recursion, immutable locals, and bounded calls.
- Latest completed main-branch CI run #292 passed 140 library tests, 7 CLI tests, 3 conformance integration tests, formatting, Clippy with warnings denied, and CLI smoke checks on Rust 1.101.0.
- Do not alter v0.1/v0.2 semantics or limits.

## 4. v0.3 status — exact distinction

The owner approved the **high-level bounded structured-data direction** on 2026-12-28:
- Records and tagged variants.
- Exhaustive match.
- Fixed-size arrays.
- Explicit `var` locals with restricted assignment.
- `while` loops with deterministic fuel.
- User-defined variants for ordinary success/error outcomes.

The detailed contract remains a draft. No v0.3 feature implementation is authorized. PR #40 is a design/research PR, not a production implementation PR. Its probes are registered only under `#[cfg(test)]` and are not wired into compiler, IR, verifier, CLI, or interpreter.

Current PR #40 head: `67cb21510f6362b1cc73b5be76a9d055dc5b84c2`. CI run #327 passed formatting, Clippy, tests, and CLI smoke checks (162 library, 7 CLI, 3 conformance integration tests).

## 5. Existing v0.3 probes and what they do not prove

- `src/v03_layout_probe.rs`: checked type-graph layout, cycle/depth/size boundary model.
- `src/v03_arena_probe.rs`: bounded logical slots, snapshot copy, preflight storage/fuel atomicity.
- `src/v03_frame_probe.rs`: explicit frame lifetime and retained aggregate-slot budget model.
- `src/v03_budget_probe.rs`: unified logical ledger for frame slots, temporary slots, and task entries; checks category/combined caps and atomic reservation/release.

These are useful isolated test models. They do **not** yet establish:
- Scoped ownership/RAII guarantees for temporary storage.
- Actual task/frame/temp heap allocation behavior.
- Real process-memory ceilings or portable byte limits.
- Production interpreter integration.
- Approved language resource limits.

The budget probe uses logical counters, not an actual allocator. Do not overstate its guarantees.

## 6. Active issue and acceptance contract

Issue #41: https://github.com/Ayhan8286/darkmatter/issues/41

It requires evidence-backed decisions for:
1. Canonical logical aggregate layout and bounded value representation.
2. Checked, cycle-rejecting type layout.
3. Exact compile-time limits.
4. Exact runtime limits for values, frames, temporaries, task/value stacks, and fuel.
5. Deterministic fuel charges for expressions, statements, loops, calls, aggregate construction/copy, match, indexing, and mutation.
6. Atomic failure behavior and stable diagnostics/spans.
7. Adversarial tests for nested arrays, large aggregates, recursive calls retaining aggregates, repeated copies, and nested loops.
8. Normative spec/grammar/diagnostic/conformance updates only after evidence and review.

Preserve frozen v0.1/v0.2 limits, ADR 0003, and no implementation before owner approval of the complete normative contract.

## 7. Next concrete work

### Step A — explicit execution-machine prototype

Build a standalone test-only model (do not integrate into production yet) with:
- Explicit frame descriptors and bounded frame stack.
- Explicit task entries and bounded task stack.
- Temporary aggregate scopes with scoped lifetime/release.
- A shared resource owner tracking simultaneously live frame slots and temporary slots.
- Scope IDs/tokens or another ownership design that makes forgotten/double release difficult or impossible.
- Failure-atomic reservation before any state mutation.

Avoid choosing `Rc<RefCell>` by default; compare borrow complexity and runtime overhead against a central execution-state owner with scope tokens/guards. The goal is clear ownership, not clever abstractions.

### Step B — adversarial lifetime tests

Cover:
- Nested temporary scopes where parent storage remains charged.
- Temporary release on normal return, early error, and nested failure.
- Recursive function frames retaining aggregate slots while temporaries are live.
- Repeated aggregate copies and simultaneous temporary accumulation.
- Task stack exact limit and one-over-limit.
- Combined frame-plus-temporary limit.
- Failed reserve leaves all counters and visible values unchanged.
- No double release, underflow, or leaked logical capacity.

### Step C — host-memory measurements

Measure actual Rust `size_of`, collection capacities, and representative allocations on CI. Clearly distinguish:
- Darkmatter logical slots/units (portable semantic budgets).
- Rust object sizes and allocator capacity (host/platform observations).
- Process memory (environment-dependent; not a portable language guarantee).

Do not claim a logical slot equals a fixed number of bytes without a defined representation and evidence.

### Step D — deterministic fuel

Define one shared fuel budget across calls and loops. Charge before an operation so exhaustion cannot partially mutate state. Specify expression/statement/loop/call/aggregate-copy/match/index/mutation costs and exact exhaustion spans. Fuel must be deterministic and independent of wall-clock time or platform.

### Step E — docs and review gates

Update issue #41 and PR #40 with evidence and current CI. Derive exact limits only after probes and measurements. Update normative v0.3 spec, grammar, diagnostics, and conformance matrix only when semantics are stable and reviewed.

**Do not start v0.3 language implementation yet.** First finish the resource contract; then ask the owner to review the complete normative spec and open a separate implementation issue only after explicit approval.

## 8. Important project-wide constraints

- Do not alter frozen v0.1/v0.2 behavior.
- Do not replace the Rust host with another language.
- Do not casually change ADR 0003.
- Do not select LLVM/MLIR or begin native code generation in issue #41.
- Do not claim Darkmatter is self-hosting or that the wider ecosystem exists.
- Keep proposals, experiments, approved direction, and implemented features clearly labeled.
