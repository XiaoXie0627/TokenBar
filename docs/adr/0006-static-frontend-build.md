# Build three typed entries and version the static delivery files

[ADR-0004](0004-bundler-free-frontend.md) made bare Cargo builds simple, but explicit script order, window globals and checks tied to one JS file make it difficult to change a feature safely across three WebViews. Supersede the no-bundler rule: use Vite for main, Hover and Toast under `frontend/`, vanilla TypeScript and the DOM for interaction, and a separate strict `tsc` check covering **all** remaining JS and new TS from the first migration stage. Migrate by feature, including callers and tests, rather than renaming files or rewriting the UI in a framework.

## Considered Options

Keeping scripts directly loadable would preserve today's workflow but leave module ordering to each HTML entry. Ignoring build output would avoid generated diffs but require a frontend build even on clean checkouts using plain Cargo, which does not run Tauri CLI build hooks.

## Consequences

Track the required static files in `frontend/dist/`, not dependencies, caches, source maps or secrets. Keep Node tooling out of the repository root and the installed app. A development checkout can temporarily embed older assets: run daily browser tests on fresh output, provide a local comparison, and require a clean rebuild comparison and tests of the **tracked** output before release, not on every PR. Keep installer output in the separate root `dist/`.
