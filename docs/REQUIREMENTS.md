# Darkmatter Initial Requirements

**Status:** Draft requirements baseline  
**Last updated:** 2026-12-26

This document translates the project vision into requirements that can guide design evaluation. It is intentionally technology-neutral.

## 1. Product requirements

| ID | Requirement | Initial acceptance evidence |
|---|---|---|
| PR-01 | A project has a structured, versioned project description. | A sample project manifest can be parsed and validated. |
| PR-02 | Developers can write a minimal Darkmatter program. | A documented example is accepted by the toolchain. |
| PR-03 | Invalid programs receive useful diagnostics. | Negative tests verify message, source span, and error category. |
| PR-04 | The toolchain can validate and execute or compile a minimal program. | A reproducible end-to-end test succeeds. |
| PR-05 | Project structure is inspectable by tools and AI agents. | A machine-readable project/symbol representation is available. |
| PR-06 | Agent actions are bounded and reviewable. | Tool permissions and change plans can be inspected and audited. |
| PR-07 | The design can support multiple targets over time. | Target-specific behavior is isolated behind documented interfaces. |

## 2. Language requirements

- **LANG-01:** Language semantics are specified independently of a compiler implementation.
- **LANG-02:** The type system is static and has documented inference rules.
- **LANG-03:** Invalid operations are rejected before execution where practical.
- **LANG-04:** Resource and memory behavior is explicitly defined.
- **LANG-05:** Concurrency and data-race behavior are explicitly defined.
- **LANG-06:** Errors and side effects have predictable, documented semantics.
- **LANG-07:** Foreign-function and unsafe boundaries are explicit.
- **LANG-08:** A conformance suite includes both accepted and rejected programs.

## 3. Compiler and tooling requirements

- **COMP-01:** Parsing preserves source spans for diagnostics.
- **COMP-02:** Name resolution and type checking are separate, testable stages.
- **COMP-03:** Intermediate representations have documented invariants and verifiers.
- **COMP-04:** Backend-specific behavior does not silently redefine source semantics.
- **COMP-05:** Builds record toolchain and dependency identity.
- **COMP-06:** Compiler errors are machine-readable as well as human-readable.
- **COMP-07:** Tests cover malformed input and adversarial input, not only happy paths.

## 4. Security and trust requirements

- **SEC-01:** Build and runtime capabilities are explicit and least-privilege.
- **SEC-02:** Third-party dependencies are identifiable and reviewable.
- **SEC-03:** Package integrity and provenance are part of the package-system design.
- **SEC-04:** AI agents receive only the permissions required for an approved task.
- **SEC-05:** Agent plans and modifications are inspectable; sensitive actions require approval.
- **SEC-06:** Threat models are maintained for package installation, build execution, runtime isolation, and agent tools.

## 5. Quality requirements

- **QUAL-01:** A clean checkout can be built and tested using documented steps.
- **QUAL-02:** Core behavior is covered by automated tests.
- **QUAL-03:** Performance is measured with reproducible benchmarks before optimization claims.
- **QUAL-04:** Public interfaces and language behavior are versioned.
- **QUAL-05:** Failures produce actionable diagnostics and preserve relevant context.
- **QUAL-06:** Supported platforms and known limitations are stated honestly.

## 6. v0.1 scope

The first release should demonstrate one complete, reliable path through the system:
- One minimal project format.
- One small language subset.
- Static checking.
- A documented intermediate representation.
- One initial execution target.
- A minimal CLI.
- Automated positive and negative tests.

The first release does not need every planned platform, a graphical IDE, a package registry, or autonomous AI development.

## 7. Open decisions

The requirements do not decide the implementation language, compiler framework, IR stack, backend, memory model, or concurrency model. Those decisions require explicit evaluation and ADRs.
