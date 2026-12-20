# Ship the static frontend directly with Tauri

> Superseded for new development by [ADR-0006](0006-static-frontend-build.md). This record describes the `ui/` build until the three entries switch together. Static delivery and the ban on root dependencies still apply.

Keep [the frontend](../../ui/index.html) directly loadable by [Tauri](../../src-tauri/tauri.conf.json) so packaging the desktop UI does not require a separate JavaScript build or a root dependency tree. This trades bundler-managed assets and transforms for explicit script ordering and paths that must work as shipped.

The [static checks](../../scripts/ci-ui-check.mjs) and [browser tests](../../tests/e2e/package.json) can use Node without making it a prerequisite for compiling frontend assets.
