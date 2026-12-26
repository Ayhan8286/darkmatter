# Darkmatter: Product Vision

**Status:** Draft  
**Last updated:** 2026-12-26

## 1. Mission

Build an AI-native software ecosystem that helps people move from intent to reliable, deployable software while keeping the system understandable, secure, portable, and under human control.

Darkmatter is an ecosystem, not merely a new syntax or compiler.

## 2. The intended experience

A person describes a desired outcome and its constraints. Darkmatter turns that intent into a structured, reviewable project model. Human developers and AI agents work against the same model. Changes are checked against types, contracts, tests, permissions, and project constraints. The toolchain produces artifacts for supported targets and records how they were built.

Conceptually:

```text
Human intent
    ↓
Project Blueprint
    ↓
Human + AI-assisted planning and implementation
    ↓
Darkmatter source and project graph
    ↓
Static checks, contracts, tests, security policy
    ↓
Intermediate representation
    ↓
Target-specific compilation and packaging
    ↓
Execution, deployment, observability, and iteration
```

This is a target experience, not a claim that these components already exist.

## 3. Strategic pillars

### AI-native development
- Machine-readable project structure and symbol information.
- Stable tool interfaces for agents.
- Explicit, reviewable plans and diffs.
- Bounded permissions and auditable actions.
- Verification integrated into agent workflows.

### Broad platform reach
The long-term ambition includes web, mobile, desktop, backend, cloud, automation, systems, and AI/ML workloads. These targets will be introduced in stages; each requires a clear execution and interoperability strategy.

### Performance, security, and reliability
- Static guarantees where practical.
- Memory and concurrency safety.
- Capability-oriented access to sensitive resources.
- Reproducible builds and dependency integrity.
- Benchmarks, fuzzing, testing, and threat modelling.

## 4. Product boundaries

Darkmatter should provide a coherent core: language semantics, project model, compiler interfaces, package/build model, runtime contracts, and agent integration.

It should not attempt to replace every database, cloud provider, UI framework, model runtime, or developer tool on day one. Mature external systems should be integrated when doing so is safer and more effective than rebuilding them.

## 5. Non-goals for the first milestone

- A universal operating system.
- A complete replacement for every existing programming language.
- A custom foundation model.
- A production-ready package registry.
- Support for every platform.
- Claims of formal verification before the guarantees and proof obligations are defined.

## 6. Success criteria

Progress is measured by working, testable capabilities—not by the number of planned subsystems. Every milestone should state:
- What a user can do that they could not do before.
- What correctness and security properties are checked.
- Which platforms and environments are actually supported.
- Performance and resource measurements.
- Known limitations and deferred work.
