# Share one incremental index across usage views

The overview, model breakdown, sharing heatmap, and tray need overlapping totals from the same growing history. Share a [persistent incremental index](../../src-tauri/src/token_index.rs) rather than parsing each session separately for each view. Reusing unchanged entries and combining concurrent scans reduces background work and keeps deduplication consistent.

Compacting older entries into daily totals can preserve recorded usage after a provider removes its logs. Those totals are not a backup of individual requests and cannot reconstruct missing request timings.
