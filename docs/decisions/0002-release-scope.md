# 0002 — Freeze the alpha release scope

**Accepted:** 2026-12-09 · **Decisions:** D1, D4

## Decision

`0.1.0-alpha` ships ten component entries: `Text`, `Heading`, `Button`, `IconButton`, `Card` (including Header, Content, and Footer), `Separator`, `Badge`, `Icon`, `Input`, and `Spinner`. Spinner is no longer optional: its implementation and playground story are already in the slice. Root/init and theme configuration are infrastructure, not additional components.

The release gate is a fresh app depending only on `orbit-ui` by path, rendering a themed Button, Card and Input, with a single GPUI dependency. The playground must demonstrate runtime theme switching and provide light and dark baselines. Each component must still satisfy the [definition of done](../../PLAN.md#6-definition-of-done-per-component), including documented accessibility limits where native support is absent.

## Deferred

- **M2:** Skeleton, the wider core catalog, and additional Badge variants.
- **M3:** Advanced form controls and Input hardening, including undo/redo and word navigation.
- **M4 and later:** Motion engine, managed overlays and focus traps, then virtualised data views and higher-level patterns.
- **M7:** Public documentation site and distribution work. Alpha documentation is rustdoc, the playground, and the path-only example.
