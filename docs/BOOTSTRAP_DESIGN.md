# DM-LANG staged bootstrap and self-hosting design

**Status:** Proposed design for issue #14; non-normative  
**Date:** 2026-12-26

## 1. Goal and terminology

Self-hosting means the compiler for DM-LANG is itself implemented in DM-LANG. It does not mean the language is implemented in Rust, nor does it mean the Rust compiler must be deleted.

- **Stage 0 (Rust host):** the current Rust compiler, extended over time to support later DM-LANG versions.
- **Stage 1 (DM-LANG compiler):** compiler source written in DM-LANG and compiled by Stage 0.
- **Stage 2 (self-rebuild):** Stage 1 compiles the same compiler source to produce a new compiler executable/artifact.
- **Reference implementation:** the Rust frontend/interpreter remains available for semantic comparison and as a recovery path.

The existing v0.1 interpreter is not yet capable of building a self-hosted compiler. These stages describe a future milestone, not current functionality.

## 2. Recommended bootstrap path

### Phase A — Strengthen the host compiler

Continue implementing the language in Rust under accepted ADR 0003. Keep the Rust compiler's frontend, typed IR, verifier, and reference interpreter aligned with normative specifications and conformance tests.

Before bootstrap work:
- Define compiler host APIs and their capabilities.
- Define deterministic build inputs and outputs.
- Define the language memory/allocation model.
- Define multi-file module and build graph semantics.
- Define structured errors, strings/bytes, collections, and test support.
- Keep host APIs narrow and permissioned.

### Phase B — Implement the compiler in DM-LANG

Write a small compiler implementation in DM-LANG, preferably in layers:
1. Source and token model.
2. Lexer.
3. Parser and syntax tree.
4. Name/module resolution.
5. Type checking.
6. Typed IR construction and verification.
7. Reference execution or a minimal compiler driver.

Use a deliberately constrained compiler feature set and target first. The first self-hosted compiler may emit or interpret only the existing verified IR; native code generation is not a prerequisite.

Stage 0 compiles the DM-LANG compiler source into a Stage 1 artifact. Stage 1 must pass the same language conformance corpus and produce the same observable results as Stage 0 for the supported language.

### Phase C — Self-rebuild

Use Stage 1 to compile the exact same compiler source and produce Stage 2.

Compare Stage 1 and Stage 2:
- If outputs are deterministic and byte-for-byte reproducible, compare artifact hashes.
- If outputs include nondeterministic metadata, define a canonical normalized artifact representation and compare that instead.
- Compare compiler version/build metadata separately from semantic output.
- Run the same conformance and negative-test corpus through Stage 0, Stage 1, and Stage 2.

A successful self-rebuild is necessary but not sufficient evidence of compiler correctness.

## 3. Trust model

The Rust Stage 0 compiler remains the initial trusted bootstrap root. A Stage 1 compiler is not trusted merely because it compiled itself.

Trust grows through independent evidence:
1. Normative language specifications and versioned conformance fixtures.
2. Independent IR verification before execution or backend lowering.
3. Differential execution against the permanent Rust reference interpreter.
4. Stage 0/Stage 1/Stage 2 agreement on the same corpus.
5. Reproducible builds and artifact provenance.
6. Reviewable compiler source and build scripts.
7. Fuzzing and malformed-input robustness for source and IR boundaries.
8. A future diverse double-compiling (DDC) experiment, if compiler trust requirements justify it.

### Diverse double-compiling

DDC can help detect a compromised or miscompiling bootstrap compiler by using a separate trusted compiler implementation to compile the self-hosting compiler. It is not an automatic guarantee and is not a first bootstrap requirement. Consider it only when there are two genuinely independent implementations and a well-defined artifact comparison method.

## 4. Determinism and reproducibility

The build process should eventually record:
- Exact source revision and source tree hash.
- Language version and compiler version.
- Stage compiler identity and hash.
- Host API/SDK version.
- Target triple and relevant configuration.
- Dependency lock state (when packages exist).
- Build flags and environment inputs.
- Output artifact hash and provenance metadata.

The compiler should avoid reading ambient environment state unless explicitly declared as an input. Filesystem traversal order, timestamps, randomized hash iteration, and absolute paths must not silently affect generated artifacts.

For an interpreter-hosted Stage 1, reproducibility means deterministic compiler behavior and deterministic outputs for the same inputs, even if the output is not yet a native executable.

## 5. Verification matrix

| Check | Stage 0 | Stage 1 | Stage 2 |
|---|---|---|---|
| Compiler builds from source | Rust toolchain builds it | Stage 0 builds DM-LANG compiler source | Stage 1 rebuilds same source |
| Positive conformance suite | Required | Required | Required |
| Negative/diagnostic suite | Required | Required | Required |
| IR verifier | Required | Required | Required |
| Reference interpreter differential checks | Oracle | Compare where execution modes overlap | Compare where execution modes overlap |
| Artifact reproducibility | Record | Compare Stage 1 output | Compare Stage 2 output |
| Source/build provenance | Record | Record | Record |

The exact comparison boundary must be specified before calling the bootstrap reproducible.

## 6. Security and host capability boundary

A self-hosted compiler must not receive ambient unrestricted access. Host operations should be explicit capabilities:
- Read declared source inputs.
- Write declared build outputs.
- Access only approved project paths.
- Receive command-line arguments through a defined interface.
- Exit with defined status codes.

Network access, arbitrary process execution, environment-variable access, and package installation should not be implicit compiler privileges. They require separate design and permission boundaries.

The compiler must enforce source, token, AST, recursion, memory, and execution limits. Hostile source files must not be able to cause unbounded allocation, stack exhaustion, hangs, or uncontrolled filesystem writes.

## 7. Native code generation is not a bootstrap prerequisite

The first self-hosted compiler can run on the permanent reference interpreter. This keeps language semantics, compiler implementation, and backend selection separate.

A native backend should be pursued when there is a concrete performance or deployment requirement. Future native output must be checked against the reference interpreter using the shared conformance suite and differential tests. LLVM remains only the leading candidate under ADR 0003; no binding or version is selected.

## 8. Milestone gates

1. **Language foundation:** multi-function programs and typed branching (proposed v0.2).
2. **Compiler data structures:** records, variants, collections, loops, and error/result types.
3. **Compiler environment:** strings/bytes, modules, controlled host APIs, build/test support.
4. **Self-hosting readiness:** memory/resource model, deterministic build graph, stable IR and compiler APIs.
5. **Stage 1:** DM-LANG compiler source builds under Rust Stage 0 and passes conformance.
6. **Stage 2:** Stage 1 rebuilds compiler source; output comparison and conformance pass.
7. **Trust hardening:** independent implementation checks, fuzzing, reproducible provenance, and possibly DDC.

Do not skip gates or label an interpreter-hosted compiler as native self-hosting without stating the execution model.

## 9. Recommendation

Retain Rust as Stage 0 and as the permanent reference implementation. Build expressive DM-LANG semantics before native code generation. Introduce compiler-oriented data structures and host APIs in later, separately specified milestones. Require Stage 0/1/2 conformance, independent verification, and reproducible artifacts before describing the compiler as self-hosting and trustworthy.
