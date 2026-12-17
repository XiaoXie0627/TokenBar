# Query live allowances through unmodified official CLIs

Providers expose different local interfaces. Use a provider-specific adapter to translate the official CLI's output into a shared quota snapshot, rather than requiring every provider to support one protocol or deriving remaining quota from token counts. This preserves [Zero-OAuth](0001-zero-oauth-security-boundary.md) at the cost of maintaining parsers as the tools change.

For example, [Codex](../../src-tauri/src/codex_quota.rs) uses a local app-server protocol while [Kimi](../../src-tauri/src/kimi_quota.rs) reports usage through a terminal. An offline-only source can contribute token usage without supplying a live allowance.
