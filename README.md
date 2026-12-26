# Darkmatter

**An AI-native universal software ecosystem.**

Darkmatter is a long-term research and engineering project exploring a coherent software ecosystem in which humans and AI agents can specify, build, verify, run, and evolve software across platforms.

The project is being developed deliberately. Foundational decisions are documented, specifications precede implementation, and changes to core architecture require evidence and an Architecture Decision Record (ADR).

## Project status

**Stage:** Foundation and architecture definition  
**Version:** 0.1.0-dev  
**Implementation status:** No production compiler or runtime exists yet.

This repository currently establishes the project's vision, design constraints, architecture questions, and initial roadmap. It must not be mistaken for a working compiler.

## Vision

A developer should be able to express intent, collaborate with capable AI agents, inspect and verify proposed changes, and produce reliable software for multiple execution environments—without surrendering control, security, or understanding.

The intended ecosystem includes:

- **Blueprint:** structured project intent, requirements, constraints, targets, and permissions.
- **Language:** a readable, precise, statically typed language with explicit semantics.
- **Compiler:** parsing, semantic analysis, type checking, intermediate representations, optimization, and backends.
- **Runtime and SDK:** consistent APIs for platform capabilities and application development.
- **Intelligence layer:** agent coordination, project context, change planning, and verification.
- **Studio and CLI:** tools for human-led and agent-assisted development.
- **Package and build system:** reproducible builds, dependency management, package integrity, and supply-chain security.

## Engineering principles

1. **No disposable foundations.** Early implementation should use the intended long-lived architecture, not a throwaway language or compiler that must be rewritten.
2. **Specifications before assumptions.** Language and platform behavior must be documented precisely before being treated as settled.
3. **Evidence over fashion.** Technology choices require explicit trade-off analysis and validation.
4. **Human control.** AI agents propose and perform bounded work; changes remain inspectable, testable, and permissioned.
5. **Security by design.** Trust boundaries, capabilities, dependency integrity, and safe defaults are foundational concerns.
6. **Correctness is measurable.** Tests, conformance suites, benchmarks, and security checks grow with the implementation.
7. **Interoperability matters.** Darkmatter should integrate with existing ecosystems rather than recreate every mature tool prematurely.
8. **Architecture changes are deliberate.** Significant changes require an ADR describing context, options, consequences, and evidence.

## Repository map

```text
.
├── docs/              # Vision, architecture, and design documents
├── decisions/         # Architecture Decision Records (ADRs)
├── spec/              # Normative and draft language specifications
├── roadmap/            # Milestones and acceptance criteria
├── examples/           # Small illustrative Darkmatter programs
└── README.md
```

## AI continuity and project handoff

This repository is designed to be portable across ChatGPT chats and other AI models. Any assistant must begin with [AI_CONTEXT.md](AI_CONTEXT.md) and follow [AGENTS.md](AGENTS.md). The verified state and session handoff live in [docs/PROJECT_STATE.md](docs/PROJECT_STATE.md) and [docs/AI_HANDOFF.md](docs/AI_HANDOFF.md). A copy/paste [new-chat starter prompt](docs/SESSION_STARTER_PROMPT.md) is available for models without repository context.

## Current priorities

1. Define product boundaries and non-goals.
2. Evaluate compiler, IR, runtime, and interoperability foundations.
3. Write the language's semantic and safety principles.
4. Define a small, coherent v0.1 language subset.
5. Implement a vertical slice in the selected long-term implementation stack.
6. Establish conformance tests and reproducible development workflows.

See [the v0.1 roadmap](roadmap/V0.1.md), [architecture overview](docs/ARCHITECTURE.md), and [decision records](decisions/).

## Contributing and project decisions

This project is currently founder-led. Before implementing a major subsystem, write down its purpose, interfaces, invariants, risks, and validation strategy. Do not silently change a settled interface or technology choice.

No license has been selected yet. Until a license is added, standard copyright restrictions apply; public visibility does not grant permission to reuse the code.

## Compiler foundation

The compiler core is planned in Rust, with a Darkmatter-owned typed IR and a permanent reference interpreter. Native code generation remains a separate backend decision; LLVM is the leading candidate, while MLIR is deferred until justified by concrete requirements. See the technology decision brief, compiler blueprint, and ADR 0003.


## v0.1 language specification

The first normative language subset is defined in [DM-LANG-0.1](spec/V0.1_LANGUAGE_SPEC.md), with a [grammar extract](spec/V0.1_GRAMMAR.ebnf.md). It defines a single `main` function, immutable local bindings, i64 arithmetic, checked runtime behavior, diagnostics, and conformance examples. The compiler implementation has not started yet.

## Build and run the current v0.1 implementation

The repository contains an early compiler and reference interpreter for the DM-LANG-0.1 subset. It is not yet a stable release and does not support the deferred language features listed in the specification.

**Required toolchain:** Rust 1.101.0 (pinned in `rust-toolchain.toml`).

From the repository root:

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets
cargo run -- check examples/hello.dm
cargo run -- run examples/hello.dm
```

The final command should print `42`.

The `dm` CLI currently supports:
- `dm check <file.dm>` — lex, parse, semantically validate, lower to typed IR, and verify.
- `dm run <file.dm>` — perform the same checks, then execute the verified IR with the reference interpreter.


## Executable language conformance

The specification examples are mirrored in `tests/fixtures/` and exercised by `tests/conformance.rs`. The latest verified CI run (#38) passed 27 unit tests and 3 integration tests, plus formatting, Clippy, and CLI smoke checks.

