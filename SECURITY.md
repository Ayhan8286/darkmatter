# Security Policy

Security is a core design requirement for Darkmatter, including its compiler, package/build system, runtime, and AI-agent interfaces.

## Reporting a vulnerability

Please do not publish exploitable vulnerability details in a public issue.

Use GitHub's private vulnerability reporting feature for this repository if it is enabled. If private reporting is unavailable, contact the repository maintainer through a private channel before sharing technical details publicly.

A useful report includes:
- Affected commit, version, or component.
- Preconditions and impact.
- Minimal reproduction steps or proof of concept.
- Any known mitigations.

Do not include real credentials, personal information, or third-party secrets in a report.

## Scope

The project is early-stage and does not yet provide a production runtime or package registry. Security claims must be limited to behavior that has actually been implemented and tested.

## Design expectations

- Treat source files, packages, build scripts, plugins, and agent-generated changes as untrusted inputs.
- Use least-privilege permissions.
- Make sensitive capabilities explicit.
- Keep secrets out of source control and build logs.
- Validate dependencies and build inputs.
- Add threat models and security tests as components become executable.
