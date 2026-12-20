# Keep Replay generation independent of collection and export

[ADR-0003](0003-incremental-token-index.md) shares usage history, but discovering a desktop source can also advance a capture cursor. Build each calendar-year Replay from existing records and retained summaries in a private projection; even cancellation or partial failure must leave the shared index, capture database and cursors unchanged. Offer collection as a separate, optional action before generation rather than refreshing implicitly.

## Consequences

Skipping collection can omit recent activity. Report coverage explicitly: natural log expiry limits detail, whereas a known read failure for a selected source permits preview only. Require a successful retry or a new valid scope before any export. Presentation and explicit export consume the same report; neither invents request timings from daily totals.
