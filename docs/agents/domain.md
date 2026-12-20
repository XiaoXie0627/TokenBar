# Domain docs

TokenBar has a single context: monitoring AI coding tool quotas and usage. The desktop UI, CLI adapters, and offline reports share its vocabulary.

## Before exploring

Read [GLOSSARY.md](../../GLOSSARY.md) and the relevant architecture decision records (ADRs) under [docs/adr/](../adr/):

- Provider access: [Zero-OAuth](../adr/0001-zero-oauth-security-boundary.md) and [official CLI adapters](../adr/0002-official-cli-quota-adapters.md).
- Usage totals and history: [incremental token index](../adr/0003-incremental-token-index.md).
- Frontend builds, entry points and releases: [typed build and static delivery](../adr/0006-static-frontend-build.md) supersedes the build constraint in [ADR-0004](../adr/0004-bundler-free-frontend.md).
- Provider state, IPC and window projections: [Rust-owned state](../adr/0007-rust-owned-state.md). For native display also read [Linux tray](../adr/0005-linux-native-tray.md).
- Alert thresholds, recovery, scheduling and delivery: [observed quota alerts](../adr/0008-observed-quota-alerts.md).
- Annual collection, reporting and export: [read-only Replay](../adr/0009-read-only-replay.md) alongside the incremental index.

For module ownership and cross-feature invariants, see the [target architecture](../architecture/README.md). For sequencing and acceptance checks, use the [migration plan](../architecture/plan.md) and [checklist](../architecture/checks.md); verify actual blockers in GitHub before selecting work.

If a topic has no record, proceed without creating a placeholder.

## Use and maintain the vocabulary

Use glossary terms in issues, proposals, tests, and reviews. When a request could mean two things, state the distinction and keep the unresolved choice explicit. For example, a 5H usage window does not specify an automatic action.

Use `/domain-modeling` to record agreed terms in the glossary and durable trade-offs in the next numbered ADR. Keep implementation details in code. If a proposal conflicts with an ADR, cite its number, describe the conflict, and explain why the decision should be revisited before changing it.
