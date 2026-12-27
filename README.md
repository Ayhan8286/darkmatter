# Darkmatter

**An AI-native universal software ecosystem.**

Darkmatter is a long-term research and engineering project for a coherent environment in which people and AI agents can specify, build, verify, run, and evolve software across platforms. The language and compiler are foundational components of a broader ecosystem—not the whole product.

The project is developed through small, evidence-backed milestones. Normative specifications, architecture decisions, tests, and handoff documents are maintained so work can continue consistently across contributors and AI models.

## Current status — 2026-12-28

- **Project stage:** working language/compiler foundation; next language increment in design and resource-model research.
- **DM-LANG v0.1:** implemented, conformance-audited, and frozen.
- **DM-LANG v0.2:** implemented as an interpreter-backed compiler vertical slice, conformance-audited, and frozen.
- **Production compiler implementation:** Rust-hosted frontend, semantic analysis, Darkmatter-owned typed IR, independent verifier, reference interpreter, and CLI.
- **Native code generation:** not implemented. LLVM is only the leading candidate; no binding or version has been selected. MLIR is deferred.
- **v0.3:** high-level bounded structured-data direction approved; exact semantics and resource limits remain under design. No v0.3 language implementation is authorized or present on `main`.

The latest completed v0.2 main-branch verification is CI run [#292](https://github.com/Ayhan8286/darkmatter/actions/runs/52159449498) (140 library tests, 7 CLI tests, 3 conformance integration tests, formatting, Clippy with warnings denied, and CLI smoke checks on Rust 1.101.0). The latest v0.3 research-branch verification is run [#327](https://github.com/Ayhan8286/darkmatter/actions/runs/52162119321); it validates test-only research probes and does not mean v0.3 is implemented.

## Mission and long-term vision

Darkmatter's owner-approved mission is to **build an open, verifiable, AI-native foundation that unifies software creation and scientific computing, accelerates the development of artificial intelligence, and expands humanity's ability to solve difficult problems.**

The intended long-term feedback loop is that Darkmatter helps people build and improve AI systems, while increasingly capable AI systems help people research, test, and improve Darkmatter. This is an ambition to validate with measurable outcomes, not a claim of exponential progress or autonomous self-improvement.

The ecosystem aims to make application, web, backend, mobile, desktop, systems, cloud, machine learning, AI model development, and scientific computing work together through shared foundations and interoperable interfaces. Unified does not mean forcing every workload into one abstraction or building every subsystem at once.

See [MISSION.md](docs/MISSION.md) for the full mission, principles, and success measures.

## Product vision

The intended ecosystem includes:

- **Blueprint / project model:** structured intent, requirements, constraints, targets, dependencies, and permissions.
- **DM-LANG:** a readable, statically typed language with explicit semantics.
- **Compiler and execution:** typed intermediate representations, independent verification, reference execution, and future backends.
- **Runtime and SDK:** safe, well-defined platform capabilities.
- **Intelligence layer:** agent planning, project understanding, bounded changes, and verification.
- **Studio and CLI:** human-led and agent-assisted development tools.
- **Package and build system:** reproducible builds, dependency integrity, provenance, and supply-chain security.
- **Platform integrations:** staged support for web, mobile, desktop, backend, cloud, systems, and AI/ML workloads.

These are long-term goals, not claims that all ecosystem components exist today.

## DM-LANG versions

| Version | Status | Key capabilities |
|---|---|---|
| 0.1 | Frozen and implemented | Single `main`, immutable `let`, checked `i64` arithmetic |
| 0.2 | Frozen and implemented | Multiple functions, typed parameters/calls, `i64`/`bool`, comparisons, conditional expressions, bounded recursion |
| 0.3 | Design/research only | Proposed records, tagged variants, exhaustive match, fixed arrays, restricted mutation, while loops, deterministic fuel |

The CLI preserves compatibility: invocations without a version selector use v0.1. Select v0.2 explicitly:

```sh
cargo run -- check --language-version 0.2 examples/hello.dm
cargo run -- run --language-version 0.2 examples/hello.dm
```

The v0.3 proposal is not a language contract and must not be treated as implemented syntax.

## Build and run

**Required toolchain:** Rust 1.101.0 (pinned in `rust-toolchain.toml`).

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets
cargo run -- check examples/hello.dm
cargo run -- run examples/hello.dm
```

The final command prints `42`. The CLI currently supports:

- `dm check <file.dm>` — compile, type-check, lower to typed IR, and verify.
- `dm run <file.dm>` — perform the same checks, then execute verified IR with the reference interpreter.
- `--language-version 0.2` after the command — explicitly select v0.2; the default remains v0.1.

The repository currently has no third-party Rust dependencies in the compiler crate and forbids unsafe Rust in the library.

## Architecture decisions

[ADR 0003](decisions/0003-rust-compiler-core-and-semantic-ir.md) is accepted:

- Rust is the compiler and core-tooling implementation language (Stage 0); it is **not** the Darkmatter source language.
- DM-LANG has its own syntax, semantics, type system, and Darkmatter-owned typed IR.
- The independent verifier is a mandatory trust boundary.
- The permanent reference interpreter executes verified IR and remains the semantic reference for future backends.
- Code generation remains backend-neutral.
- LLVM is a candidate only; MLIR is deferred until concrete requirements justify it.
- Self-hosting is a future milestone, not an existing capability.

## Current design work

- [PR #40 — DM-LANG v0.3 design and resource research](https://github.com/Ayhan8286/darkmatter/pull/40) is open and contains non-normative review drafts plus isolated test-only probes.
- [Issue #41 — aggregate layout, storage budgets, and deterministic fuel](https://github.com/Ayhan8286/darkmatter/issues/41) tracks the evidence required before a normative v0.3 specification can be frozen.
- [PR #39 — canonical handoff refresh](https://github.com/Ayhan8286/darkmatter/pull/39) is merged.

The v0.3 probes are not connected to the production compiler, typed IR, verifier, CLI, or interpreter. Their test constants are not approved language limits. No implementation work may begin until the complete normative contract is reviewed and approved and a separate implementation issue is opened.

## Repository guide

- `AI_CONTEXT.md` — canonical portable context for AI contributors.
- `AGENTS.md` — mandatory contributor/agent operating rules.
- `docs/PROJECT_STATE.md` — current verified project snapshot.
- `docs/AI_HANDOFF.md` — exact continuation instructions and next task.
- `docs/PROJECT_HISTORY.md` — preserved chronological project-state log.
- `docs/ARCHITECTURE.md` and `decisions/` — architecture and accepted decisions.
- `spec/` — normative frozen language specs and clearly marked drafts.
- `roadmap/` — staged project milestones.

## Engineering principles

1. **Specifications before assumptions.** Freeze observable behavior before implementation.
2. **Evidence over fashion.** Use tests, experiments, measurements, and explicit trade-offs.
3. **Human control.** AI-generated changes remain inspectable, permissioned, and testable.
4. **Security by design.** Treat source, dependencies, plugins, build scripts, and agent output as untrusted.
5. **Correctness is measurable.** Maintain conformance, adversarial, and resource-boundary tests.
6. **Compatibility is deliberate.** Frozen versions do not silently change.
7. **Architecture changes require an ADR.** Do not casually switch core technologies.

No license has been selected. Until one is added, standard copyright restrictions apply.
