# Decide quota state once in Rust, project it per consumer

A signed-out account can disappear from the dashboard while a tray preview still shows its cached quota. Rust owns provider capabilities, snapshot validity, persisted settings and the selection of quota values for display; native surfaces and WebViews consume those decisions rather than parsing errors or selecting groups independently. Keep refresh activity, availability and charging model independent so a temporary failure does not redefine a provider.

## Consequences

Persist explicit invalidation across restarts and legacy cache fallbacks. A transient failure may leave a labelled historical value; neither an invalid snapshot nor a stale one is evidence for an alert. Local usage is independent of login.

Separate WebViews cannot share a JavaScript store. Each uses feature-scoped Zustand vanilla state for interaction and subscribes only to the Rust projections it needs. Share transport and subscription management, not one global command registry in the UI. Until type generation is reconsidered, verify minimal handwritten wire types against actual Rust serialization, including omitted fields and decimal strings.
