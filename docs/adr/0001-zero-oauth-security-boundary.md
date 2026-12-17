# Keep provider credentials outside TokenBar

A quota monitor does not need to act as a second authenticated client. Leave login, credential storage, token refresh, and vendor requests to official tools so monitoring does not expose the user's credentials to TokenBar. This rules out reading keychains, API keys, or OAuth tokens and calling vendor APIs directly, even when an official tool cannot report a quota.

Local usage scans are read-only. The [GitHub Releases updater](../../src-tauri/src/updater.rs) is a separate network path, not a provider integration. See the [security boundary](../../AGENTS.md#security--architecture-invariants) and [Zero-OAuth rationale](../../README.md#why-zero-oauth).
