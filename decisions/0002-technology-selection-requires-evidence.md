# ADR 0002: Core technology choices require evidence

- **Status:** Accepted
- **Date:** 2026-12-26

## Context

The project has a long time horizon and the cost of replacing foundational technologies can be high. Premature commitment is also risky: familiar or fashionable tools may not fit the required semantics, targets, or maintenance constraints.

## Decision

No core implementation technology is considered final solely because it has been proposed. Major choices must be evaluated against documented requirements and recorded in an ADR before implementation depends on them.

Candidate technologies may be prototyped only when the experiment answers a specific decision question and does not become an unacknowledged production foundation.

## Evaluation criteria

- Semantic and architectural fit.
- Performance and scalability.
- Security and supply-chain posture.
- Cross-platform support.
- Debugging and developer tooling.
- Ecosystem maturity and maintenance burden.
- Interoperability.
- Long-term migration cost.

## Consequences

- The project avoids casual technology switching.
- Decisions may take longer, but should reduce expensive reversals.
- Once a choice is accepted, changing it requires new evidence and a superseding ADR.
