# Repository Guidelines

## Project Structure & Module Organization

- `src-tauri/src/`: Rust + Tauri v2 backend — `lib.rs` (tray, lifecycle, IPC handlers), `*_quota.rs` (official CLI adapters, e.g., `codex_quota.rs`, `pty_quota.rs`), `token_index.rs` / `token_usage.rs` / `request_metrics.rs` / `retention_audit.rs` (offline log analytics), `storage.rs`, `alerts.rs`, and `updater.rs`.
- `ui/`: Current static frontend (`index.html`, `hover.html`, `toast.html`) served via `frontendDist: "../ui"`. Until the coordinated cutover, use these paths and the commands below. The [migration plan](docs/architecture/plan.md) describes future tooling, not installed commands.
- `tests/e2e/`: Isolated Node + Playwright smoke suite (`e2e.spec.mjs`) with mocked Tauri IPC.
- `scripts/`, `src-tauri/icons/`, `assets/readme/`, `release-notes/`: Static checks (`ci-ui-check.mjs`), macOS bundler (`build-macos-app.sh`), app/README assets, and `v<version>.md` release notes.

## Build, Test, and Development Commands

- `cd src-tauri && cargo run`: Build and launch the desktop tray app locally.
- `cd src-tauri && cargo test --locked`: Run all Rust unit tests.
- `cd src-tauri && cargo clippy --locked --all-targets -- -D clippy::correctness -D clippy::suspicious -D unused_imports -D unused_variables -D dead_code`: Run CI Rust lint checks.
- `node scripts/ci-ui-check.mjs`: Verify version parity, JS syntax, HTML asset links, `I18N` `en`/`zh` parity, DOM IDs, and Tauri `invoke` handlers.
- `npm --prefix tests/e2e ci && npm --prefix tests/e2e test`: Install E2E deps and run headless Chromium tests.
- `./scripts/build-macos-app.sh` or `cd src-tauri && cargo tauri build`: Package `dist/VibeBar.app` or cross-platform installers.

## Coding Style & Naming Conventions

- **Rust**: Standard `rustfmt` (4-space indent), `snake_case` files/functions, `PascalCase` types, `SCREAMING_SNAKE_CASE` constants; name provider adapters `<provider>_quota.rs`.
- **Frontend**: Vanilla DOM, 2-space indent, double quotes, semicolons, `camelCase` JS/TS symbols and `kebab-case` HTML IDs/CSS classes. Keep English and Chinese keys and value types matched. [ADR-0006](docs/adr/0006-static-frontend-build.md) permits Vite in `frontend/` for the migration, never root `node_modules`. From the first migration stage, strictly check all legacy JS and new TS; Vite does not type-check.
- **Feature changes**: Follow the [module ownership rules](docs/architecture/README.md). Move callers, types and behavior tests together. Rust decides quota validity and persisted settings; WebViews own interaction state. Review growing files for unrelated responsibilities, not a line-count quota.

## Testing Guidelines

- Add Rust tests in inline `#[cfg(test)] mod tests` blocks (`#[test]` with descriptive `snake_case` names). [Push CI](.github/workflows/ci.yml) tests Linux and Windows on `dev` and `main`. Check `CI Gate` on the integrated commit for `rust-test`, `rust-lint`, and `ui-e2e`; coverage is advisory.
- For UI or IPC changes, run `node scripts/ci-ui-check.mjs` and add mocked-IPC `describe`/`it` cases in `tests/e2e/e2e.spec.mjs`. During migration, use the [acceptance checklist](docs/architecture/checks.md) for wire samples, negative checks, desktop evidence and the release-only tracked-output comparison.

## Commit & Pull Request Guidelines

- Use Conventional Commits: `<type>(<scope>): <summary>` (e.g., `feat(providers): ...`, `fix(codex): ...`, `chore(release): ...`).
- [PR CI](.github/workflows/pr-ci.yml) checks only the proposed diff against the target branch. Run relevant tests locally before submitting. Include a clear summary, linked issues, and UI screenshots for visual changes. Keep `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`, and `release-notes/v<version>.md` synchronized on releases.

## Security & Architecture Invariants

- Preserve the **Zero-OAuth** boundary: never read OS Keychains, API keys, or OAuth tokens, and never call AI vendor HTTP APIs. Query quotas only via unmodified official CLIs, keep log scans read-only, and limit network calls to `updater.rs` (GitHub Releases).

## Agent skills

### Issue tracker

For specs, flat `T01`, `T02` task ordering and [TODO.md](TODO.md) sync, use GitHub Issues in `XiaoXie0627/TokenBar`. See [issue-tracker.md](docs/agents/issue-tracker.md).

### Triage labels

When triaging or choosing work, use the five standard roles and readiness criteria in [triage-labels.md](docs/agents/triage-labels.md).

### Domain docs

Before exploring a feature or proposing a design, read the single-context glossary and relevant architecture decisions as described in [domain.md](docs/agents/domain.md).
