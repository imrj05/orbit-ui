# 0005 — Bundle original SVGs for M1

**Status:** Accepted for the M1 fallback. Selection of a larger third-party icon family remains open.

## Decision

Orbit UI ships 20 hand-authored outline SVGs in [`crates/orbit-icons/assets`](../../crates/orbit-icons/assets). All 20 are original Orbit UI assets, not imports from Hugeicons, Lucide, or another library. They are covered by the repository’s MIT OR Apache-2.0 license. No third-party icon license or icon crate is needed for this slice.

Use `IconName` for bundled icons and `Icon::custom` for host-supplied SVGs. Register custom packs with `IconAssets::register_icon_pack` before passing the asset source to GPUI’s `Application::with_assets`. Wrap an existing host asset source with `IconAssets::new` so other assets still resolve. Custom packs are supplied by the consumer, who is responsible for rights to those assets.

GPUI rasterizes and caches the monochrome mask. `Icon` takes its tint from the surrounding text style, so button variants and disabled buttons supply the same color for label and icon. The built-ins have a fixed outline stroke and do not offer alternate filled versions. Use visible text or a descriptive action label on icon-only controls; GPUI native accessibility remains a separate verification item.

Hugeicons redistribution terms have not been verified for a specific edition. Do not bundle any of those assets without completing that review. The original set allows alpha work to proceed independently.
