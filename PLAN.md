# Orbit UI — Build Plan & Progress

**Status:** M0 (foundation) — in progress; repo and workspace scaffolded
**Last updated:** 2026-12-08
**Target for first release:** `0.1.0-alpha`, published installable from a path dependency
**Source of truth for requirements:** [`PRD.md`](./PRD.md)

---

## How to read this file

- Every task is a checkbox. `[x]` means **done and verified**, not "attempted".
- Foundation and setup tasks (M0, M1, §5.4) state **Done when:** explicitly. No box flips without that check passing.
- Component and pattern items (M2–M7) do not repeat it: their check is the 15-point DoD in [§6](#6-definition-of-done-per-component), which every component instantiates. A component ticks when all 15 are true.
- `→` prefix marks a task that produces a committed artifact (file, ADR, doc).
- Progress table in [§7](#7-progress) is the single summary. Update it whenever a box flips.
- Change log at [§10](#10-change-log) records what moved and why.

**Working agreement:** this file is updated in the same commit as the work it describes. A phase cannot be marked complete while any box under it is unchecked or silently downgraded.

---

## 1. Verified facts (do not re-research)

Checked 2026-12-08. Re-verify only when a version pin changes.

| Question | Answer | Consequence |
|---|---|---|
| Is GPUI on crates.io? | **Yes.** `gpui` 0.2.2, repo `zed-industries/zed`, Apache-2.0, edition 2024 | Removes the PRD's biggest blocker. `cargo add orbit-ui` is viable. |
| Is there a second GPUI source? | **Yes.** `gpui-pre` 0.3.16 — a published snapshot of `zed@344bcda` | Two incompatible type worlds; see [D0](#d0--gpui-foundation-blocking). |
| What does gpui-kit depend on? | `gpui-base` 0.13 + `gpui-kit` 0.13 depend on **`gpui-pre` 0.3.16** (exact pin), *not* `gpui` 0.2.2 | Its primitives are only reusable on the `gpui-pre` fork. Cannot mix with `gpui` 0.2.2. |
| Is `gpui-base` publishable/redistributable? | Yes — on crates.io, from `longbridge/gpui-kit` | Adopting it is legally fine but architecturally binding (see D2). |
| Is `orbit-ui` / `orbit-theme` free? | **Yes.** Both 404 on crates.io | Names can be reserved later. |
| Does a competing library already exist? | **Yes.** `gpui-component` 0.13 — "60+ desktop UI components for GPUI", ~1.09M downloads | Orbit UI cannot win on catalog size. Must win on visual language + API + theme quality. |
| Toolchain present? | rustc/cargo **1.94.0** stable, `aarch64-apple-darwin`, macOS 27.2.1, Xcode installed | macOS-first is safe; edition 2024 available. |
| Does anything provide OKLCH maths? | **Yes.** `colorsys` 1.2 (MIT; no optional dependencies enabled in the current lockfile). gpui exposes only `Rgba`/`Hsla` — **no OKLCH type** | Colour engine is ours to own; see [D6](#d6--colour-space-oklch-is-the-source-of-truth) |
| Can gpui do IME, overlays and text measurement? | **Yes — all three verified by spike**, 2026-12-08. See [D0 spike results](#d0-spike-results--run-2026-12-08-macos-2721-arm64-rustc-1940) | Foundation confirmed; `gpui` 0.2.2 is the build target |
| Which Rust edition must Orbit use? | **2024** — gpui 0.2.2 is edition 2024 and its examples fail to compile under 2021 | Every crate declares `edition = "2024"` |
| Is this a git repo? | **Yes.** `main` tracks `origin` = `github.com/imrj05/orbit-ui` | Hosted macOS arm64 CI passed on the scaffold; see M0. |
| How does gpui 0.2.2 build its shaders? | `build.rs` runs `xcrun -sdk macosx metal` / `metallib`; feature **`runtime_shaders`** skips that and compiles at runtime | Since Xcode 26 the Metal toolchain is a separate download: CI installs it if missing; `runtime_shaders` is the verified fallback. |
| Does gpui 0.2.2 expose native accessibility for rendered elements on macOS? | No public element role or label API (`src/element.rs`, `src/elements/div.rs`), and the AppKit view in `src/platform/mac/window.rs:106–253` has no bridge that publishes GPUI elements as accessibility nodes. `NSTextInputClient` handles text input, not accessibility. | [Per-component limitations](docs/ACCESSIBILITY.md) are documented. This is source evidence, not a VoiceOver test. |
| Can gpui 0.2.2 export rendered window or element pixels? | No public readback API found in the pinned release. `src/window.rs:1914,2007` builds and presents a scene rather than returning pixels; `src/platform/test/window.rs:269` ignores the scene, and `src/svg_renderer.rs:83` only rasterizes SVG assets. | Use macOS window capture of the real playground for baselines. Keep GPUI tests for behavior and layout. See [capture procedure](spikes/README.md#pixel-capture--m0-spike-3); no component baseline has been captured by this spike. |

---

## 2. Decisions to make before writing component code

These are the calls the PRD explicitly defers to research. Each gets an ADR in `docs/decisions/`.

### Status at a glance

| ID | Decision | Substance | Blocker | Closes when |
|---|---|---|---|---|
| **D0** | GPUI foundation | ✅ **Official GPUI — spike passed on 0.2.2; current pin 0.3.0** | — | [Recorded in `0001`](docs/decisions/0001-gpui-foundation.md) |
| **D1** | 0.1.0 scope | Frozen: 10 components | — | [Recorded in `0002`](docs/decisions/0002-release-scope.md) |
| **D2** | Primitive ownership | In-crate for alpha | — | Confirmed in `0001` |
| **D3** | Icon family | Fallback decided; Hugeicons unresolved | ❓ **External fact unknown** — licence terms not read | Licence read + `0005` written |
| **D4** | Docs site timing | Decided: defer past 0.1.0 | — | Confirmed in `0002` |
| **D5** | Dependencies | GPUI and `colorsys` are foundational | — | [Recorded in `0003`](docs/decisions/0003-dependency-policy.md) |
| **D6** | OKLCH colour space | Decided by owner | — | [Recorded in `0004`](docs/decisions/0004-oklch-colour-system.md); PRD schema round trip passes |
| **D7** | Licence | Dual MIT OR Apache-2.0 | — | Both licence files verified in all four package listings |

**One thing is still genuinely unknown: D3's licence terms.** D0's spike has run and passed (results below). Everything else is decided and only needs recording. Do not block M0 on D3 — the fallback path is already chosen.

### D0 — GPUI foundation (blocking)

**Choice:** `gpui` **0.2.2** (official) vs `gpui-pre` **0.3.16** (newer snapshot, richer neighbour ecosystem).

**Original decision: `gpui` 0.2.2.** The project now pins the official `gpui` and `gpui_platform` 0.3.0 releases; the spike results below are from 0.2.2.
- It is the officially published release channel; `gpui-pre` is a third-party snapshot that will drift and is exact-pinned by its consumers.
- Choosing `gpui-pre` to borrow gpui-kit primitives means every Orbit UI consumer must also be on that exact snapshot, which is a worse promise for a library than "we ship primitives ourselves".
- `gpui-component` already occupies the "styled layer on gpui-kit" position. Being a second styled layer on the same primitives is a weak market position.

**Consequence, accepted deliberately:** no reuse of gpui-kit's headless primitives. Orbit UI implements its own primitive layer (focus, overlay, keyboard, selection). PRD §4 explicitly permits this. Budget for it in M1/M4.

**Mitigation if wrong:** isolate all GPUI contact behind a primitives layer + a thin `orbit-ui::gpui` re-export, so swapping the pinned source is a contained change. Through M1–M3 that layer is the `orbit_components::primitives` module (no crate yet, per PRD §6 on premature fragmentation). It is extracted into an `orbit-primitives` crate when the M4 overlay manager becomes its second consumer.

- [x] `→` Spike: build a 200-line window app against `gpui` 0.2.2 on macOS arm64 — **Done when:** it builds, runs, and settles the four questions that would invalidate the whole foundation: (1) text input + IME, (2) overlay z-order above scrolling content, (3) text measurement for truncation, (4) absence of an OKLCH colour type (already suspected — D6 assumes we own it).

#### D0 spike results — run 2026-12-08, macOS 27.2.1 arm64, rustc 1.94.0

Four binaries against `gpui =0.2.2`, built and run on this machine. **Verdict: PASS — `gpui` 0.2.2 is viable for Orbit UI.**

| Probe | Verdict | Evidence |
|---|---|---|
| **1. IME** | ✅ Pass | Platform layer implements the full `NSTextInputClient` surface (`set_marked_text`, `has_marked_text`, `valid_attributes_for_marked_text`, `firstRectForCharacterRange` → `bounds_for_range`, `characterIndexForPoint`); `update_ime_position` invalidates `NSTextInputContext` coordinates, so the candidate window is positioned. App layer is `EntityInputHandler` + `ElementInputHandler`. A preset `marked_range` rendered `にほんご` underlined with a caret — the composition path works. |
| **2. Overlay z-order** | ✅ Pass | `deferred(child).with_priority(n)` paints after ancestors while keeping layout in flow. Overlays declared **before** a scroll container painted **above** it; priority 5 above priority 1. A deferred child of the scroll container, positioned 120px into a 160px viewport, painted fully past the container's border — **escapes ancestor clips**, which is PRD §20's requirement. |
| **3. Text measurement** | ✅ Pass | `WindowTextSystem::shape_line` returned exact metrics: 61 bytes @13px → width **377.25px**, ascent 12.57, descent 2.74. `ShapedLine` derefs to `LineLayout` with public `width`/`ascent`/`descent`. `.truncate()` rendered a real ellipsis (`Truncation probe: the quick…`). |
| **4. OKLCH type** | ❌ Absent (as assumed) | Only `Hsla` and `Rgba` exist; no `Oklch`/`Oklab`. D6 holds: the colour engine is ours. |

**Constraints carried forward — these are now facts, not guesses:**

- **Edition 2024 is mandatory.** `gpui` 0.2.2 is edition 2024, and its own examples use let-chains that fail under edition 2021. Every Orbit crate must declare `edition = "2024"`.
- **`shape_line`'s `force_width` does not clamp.** Passing `Some(180.0)` for text measuring 377.25px returned 377.25px. Truncation must come from `TextOverflow::Truncate` + a constrained element width — never from `force_width`. Relevant to `Text`, `Input`, and table cells.
- **`Deferred` stores no clip bounds.** `DeferredDraw` captures `absolute_offset`, `parent_node`, and the id/text-style stacks only. That is *why* overlays escape clips — and it means viewport collision detection is entirely Orbit's job (PRD §20 placement fallback).
- **No idle repaint.** After the startup burst (~225 renders in the first 6s), the app produced ~2 renders in 5s at rest. PRD §27's "no continuous animation loops" is satisfiable. The startup burst is worth watching once real components exist.
- **The spike lives in `spikes/d0-gpui/`**, a standalone project excluded from the workspace (see `spikes/README.md`), so it can be re-run when the GPUI version pin changes. Verified building there 2026-12-08.
- **Not probed by this spike:** accessibility (screen-reader semantics) and rendering to pixels for visual regression. Both are tracked as M0 spikes 2 and 3.

- [x] `→` [`docs/decisions/0001-gpui-foundation.md`](docs/decisions/0001-gpui-foundation.md) — **Done when:** decision, alternatives, and the swap-out plan are written and dated.

### D1 — Scope cut for `0.1.0-alpha`

**Decision: 10 components, not 150.** PRD §37 calls for the smallest vertical slice.

Components: `Text`, `Heading`, `Button`, `IconButton`, `Card` (+Header/Content/Footer), `Separator`, `Badge`, `Icon`, `Input`, and `Spinner`. `Skeleton` is M2.
Infrastructure (not counted as components): `Root`/init, `ThemeProvider`.

- [x] `→` [`docs/decisions/0002-release-scope.md`](docs/decisions/0002-release-scope.md) — **Done when:** the 0.1.0 component list is frozen and the deferred list is named.

### D2 — Primitive layer ownership

Own layer (follows from D0). Scope for alpha: focus handles/rings, keyboard activation, hover/press/disabled state resolution. **Not** in alpha: focus trap, overlay manager, virtualisation.

- [x] Confirm alpha primitive boundary in `0001-gpui-foundation.md` — **Done when:** the alpha boundary (focus handles, keyboard activation, hover/press/disabled resolution) is listed, with focus trap / overlay manager / virtualisation named as explicitly out of alpha scope.

### D3 — Icon family

Hugeicons is the PRD's preference but is licence-restricted for redistribution.

- [ ] Read Hugeicons licence — **Done when:** we know whether assets may be bundled and redistributed, recorded in `0005-icon-strategy.md`.
- [x] Fallback decided: ship a small hand-authored SVG set + a `register_icon_pack()` hook — **Done when:** recorded in [`0005-icon-strategy.md`](docs/decisions/0005-icon-strategy.md) and alpha is provably not blocked on icon licensing. The 20 original SVGs are included in `cargo package --list -p orbit-icons`, and asset and pack tests pass without any third-party icon package.

### D4 — Docs website timing

**Recommendation: defer past 0.1.0.** Rustdoc + playground cover alpha. Website is an M7 item, matching PRD priority P2.

- [x] Confirm in `0002-release-scope.md` — **Done when:** M7 is annotated as the docs-site milestone and no earlier milestone references the website.

### D5 — Dependency policy

**Decision: `gpui` and `colorsys` are foundational.** Declare other crates only for explicit requirements, such as JSON parsing and grapheme-aware editing. Full manifest and rationale: [§5](#5-dependency-manifest).

- [x] `→` [`docs/decisions/0003-dependency-policy.md`](docs/decisions/0003-dependency-policy.md) — **Done when:** the allow/deny lists in §5 are recorded with reasons.

### D6 — Colour space: OKLCH is the source of truth

**Decided (product owner, 2026-12-08): OKLCH, not hex.** This replaces the earlier hand-rolled-sRGB plan and is now a hard requirement, not a "where useful". PRD §8 and §11 were amended the same day to match, so this plan and the requirements no longer disagree.

The consequence is not just "add a colour library" — it changes what a token *is*:

- **OKLCH is the authoring and state-derivation space.** The coss neutral presets also resolve pinned upstream sRGB mixes at theme setup; Orbit Dark retains its warm, low-chroma overrides. See [reference tokens and deviations](docs/DESIGN-FIDELITY.md).
- **Semantic tokens are OKLCH, and states are derived, not enumerated.** Hover/active are L/C deltas in OKLab, so a state shift is perceptually even across every hue in the system. Hex arithmetic cannot do this: `#E2795B` lightened 8% is a different perceptual step than `#EDEDED` lightened 8%.
- **One conversion boundary.** OKLCH → sRGB → `gpui::Rgba` happens once at theme-resolve time and is cached. Never per frame (PRD §11 forbids it explicitly).
- **JSON themes accept hex *and* `oklch()`**; they serialise back to hex for interchange portability, since PRD §11's example schema is hex.

**Library: `colorsys` 1.2** — MIT, MSRV 1.85 for `colorsys` itself, no optional dependencies enabled, 1.43M downloads. Chosen over `palette` 0.7.7 because `colorsys` advertises precisely our requirement list (OKLCH, CSS colour parsing, contrast, lighten/mix/rotate) in one crate, whereas `palette` is a full colour-science framework whose `default` features pull a `phf` CSS named-colour table and a derive macro we do not need. Fallback: `palette` with `default-features = false` if `colorsys` proves inadequate — revisit the public `Oklch` API if a swap is needed.

**Gamut mapping:** use the CSS Color 4 mapping provided by `colorsys` when converting to sRGB. High-chroma OKLCH can be outside sRGB; naïve clamping can shift hue. The reference and hue-tolerance checks in §5.4 remain open.

- [x] `→` [`docs/decisions/0004-oklch-colour-system.md`](docs/decisions/0004-oklch-colour-system.md) — **Done when:** token representation, conversion boundary, gamut-mapping approach, and the `colorsys`-vs-`palette` call are written down.
- [x] Verify PRD §8 and §11 stay in sync with this decision as the theme schema evolves — **Done when:** the PRD's example schema loads as-is into `orbit-theme` in a round-trip test.

### D7 — Licence

**Recommendation: dual `MIT OR Apache-2.0`.** The Rust default, and the permissive combination that composes with the foundational dependencies (gpui is Apache-2.0, colorsys is MIT). Anything more restrictive makes `cargo add orbit-ui` awkward for downstream, which contradicts PRD §3's open-source redistribution goal.

Obligation this creates, already tracked in §5.2: the M7 attribution file must list `usvg`/`resvg` (Apache-2.0 OR MIT at the locked versions) and every bundled icon's origin.

- [x] `→` `LICENSE-MIT` + `LICENSE-APACHE`, `license` field in every crate manifest — **Done when:** `cargo package --list` shows both files in each publishable crate. All four listings passed; the `orbit-icons` archive contained byte-identical copies. Keep crate-root copies in sync with the repository licences. M7 publish checks are separate.

---

## 3. Milestones

Estimates assume one developer plus agent assistance, and are for code + tests + docs, not polish passes.

| # | Milestone | Exit criteria (verifiable) | Est. |
|---|---|---|---|
| **M0** | Foundation & decisions | Repo, workspace, CI green, D0–D4 written, `gpui` spike runs | 1 wk |
| **M1** | Vertical slice → `0.1.0-alpha` | Separate app does `cargo add` by path, renders themed Button/Card/Input, theme engine switches at runtime, screenshots in light+dark | 4 wk |
| **M2** | Core components | 12 foundation components, each with 15-point DoD, visual baselines | 3 wk |
| **M3** | Forms | 10 form components incl. Select/Combobox with keyboard + typeahead | 4 wk |
| **M4** | Overlays & navigation | Motion engine, overlay manager, Dialog/Popover/Tooltip/Menu/Toast, Tabs, CommandPalette | 5 wk |
| **M5** | Desktop & data | Sidebar, Toolbar, TreeView, VirtualList, DataTable, ResizablePanel | 4 wk |
| **M6** | Patterns | 6 compositions built only from shipped components | 3 wk |
| **M7** | Distribution | docs.rs builds, `cargo publish --dry-run` clean, docs site, release approved | 3 wk |

**Total to a defensible `0.5.0`: ~27 working weeks.** `1.0.0` is a stability promise on top of that, not a separate build.

---

## 4. Phase detail

### M0 — Foundation & decisions

- [x] Verify toolchain, GPUI availability, crate-name availability, competitive baseline → see [§1](#1-verified-facts-do-not-re-research)
- [x] `→` `git init`, `.gitignore`, dual `LICENSE-MIT` + `LICENSE-APACHE` (D7), D0 spike moved into `spikes/d0-gpui/` — **Done when:** first commit exists, `Cargo.toml` declares `license = "MIT OR Apache-2.0"`, and the spike builds from its new location.
- [x] `→` Cargo workspace: `crates/orbit-ui`, `crates/orbit-theme`, `crates/orbit-components`, `crates/orbit-icons`, `apps/playground`, `examples/hello-world` — **Done when:** `cargo build --workspace` succeeds. *Do not create `orbit-primitives`/`orbit-motion`/`orbit-patterns` yet; create when a second consumer exists (PRD §6 warns against premature fragmentation).*
- [x] `→` Workspace lint config: `rustfmt.toml`, `clippy.toml`, `[workspace.lints]` denying warnings — **Done when:** `cargo clippy --workspace --all-targets -- -D warnings` passes on the skeleton.
- [ ] `→` [`AGENTS.md`](AGENTS.md), [`ARCHITECTURE.md`](ARCHITECTURE.md) skeleton — **Done when:** committed. Both guides are drafted; the commit is pending.
- [x] `→` CI: `fmt` + `clippy` + `test` + `doc` on macOS arm64 — **Done when:** green on the scaffold commit, with a step that actually compiles `gpui`. [Run 48126037977](https://github.com/imrj05/orbit-ui/actions/runs/48126037977) passed on `16c119e`, including the GPUI Metal shader build. GPU-backed visual tests are not covered by the scaffold run.
- [x] `→` Spike 2 — accessibility: does `gpui` 0.2.2 expose any accessibility tree, role or label API that VoiceOver can read? — **Done when:** the answer is recorded in §1 with evidence, and the per-component "accessibility limitation" wording required by PRD §19 is written from it.
- [x] `→` Spike 3 — pixel capture: can `gpui` 0.2.2 render a window or test window to pixels a test can save as PNG? — **Done when:** a test writes a PNG of a rendered element, or the fallback (OS screen capture of a playground window) is chosen and recorded in §1. M1's screenshots and M2's regression harness depend on this.
- [x] D0 spike + ADRs `0001`–`0002` (D0–D2, D4) — **Done when:** every box under D0, D1, D2, D4 is ticked.

### M1 — Vertical slice (`0.1.0-alpha`)

Order matters: tokens before components, components before playground, consumer test last.

- [x] `→` Token layer: primitive → semantic, authored in **OKLCH** (D6), resolved to `gpui::Rgba` once and cached — **Done when:** no component file contains a literal hex colour (enforced by a grep test in CI), and theme switching allocates no colour maths in the render path. CI runs `scripts/check-component-colors.sh`; built-in and playground palettes are resolved before rendering, and the picker installs resolved tokens.
- [ ] Light + dark palettes aligned with the pinned coss tokens, visually reviewed — **Done when:** screenshots of the neutral palettes are approved against coss and the branded Orbit Dark differences are documented. Token values and selected contrast pairs are tested; screenshots remain open.
- [x] `→` Theme engine core (`loader.rs`, `registry.rs`, PRD §11): JSON load accepting hex + `oklch()`, schema validation with typed `thiserror` errors, `extends` inheritance, partial overrides, graceful fallback for missing optional tokens, deterministic hex export — **Done when:** the PRD §11 example loads, an invalid theme returns a named error (no panic, no silent fallback), and export → import round-trips byte-identically. Registration resolves the supported colors; typography, radius, density and motion settings are preserved for export but not applied.
- [ ] Built-in themes `neutral-light`, `neutral-dark`, `orbit-dark` + runtime switching + following OS appearance — **Done when:** the playground switches all three at runtime without restart, and toggling macOS appearance updates a "system" theme live. GPUI tests verify runtime preset switching and returning to System without an override; a live macOS appearance change remains unverified.
- [ ] Density modes compact / default / comfortable (PRD §10) applied to component heights and spacing — **Done when:** Button and Input render at all three densities in the playground without layout breakage. The picker is implemented; automated layout tests cover all three modes, but the native visual pass remains open.
- [x] `→` Primitives module `orbit_components::primitives` (D2 alpha boundary): focus handles + focus-visible, Enter/Space activation, hover/press/disabled state resolution — **Done when:** Button and Input both consume it, and a test proves keyboard activation fires the same handler as a click while a disabled control fires neither. Button and Input share tab-stop and focus-ring helpers. GPUI tests cover native activation, disabled/loading behavior, traversal, and pointer versus keyboard focus cues scoped to each window.
- [ ] Typography scale (§9) with system-font fallback — **Done when:** 9 sizes render at correct px on a real window. All nine are exercised in GPUI layout tests and available in the playground specimen. Inter and Geist Mono are embedded, with system UI fallback. The real-window verification remains open.
- [x] `Root`/init API: mount theme, register assets, one obviously-correct usage in docs — **Done when:** `examples/hello-world` needs ≤10 lines to show a themed Button. The example builds in 10 code lines, the rustdoc example compiles, and GPUI tests cover keyboard navigation and repaint after a theme change.
- [x] Motion constants (§17) — the five `Duration` tokens are available as `orbit_ui::theme::motion` and covered by a value test; the engine is an M4 task.
- [ ] `Button` — 7 variants × 5 sizes × 7 states (default, hover, pressed, focused, focus-visible, disabled, loading); hover/press/focus/disabled verified by hand — **Done when:** playground grid shows every combination without a visual defect. The live grid and distinct focus-visible cue are in place. The manual visual pass, accessibility verification, and screenshots remain open.
- [ ] `IconButton`, `Card` family, `Text`, `Heading`, `Separator`, `Badge`, `Spinner` — **Done when:** each meets the 15-point DoD in §6. `IconButton` now has an implementation, playground story, and layout and activation tests. Its tooltip is not a native accessible name. The Card family is implemented in the playground, with layout and surface contrast tests. The desktop Card now uses coss's 24px insets and a subtle native shadow. See [design fidelity](docs/DESIGN-FIDELITY.md) for the remaining differences. `Text` and `Heading` share the typography scale and support wrapping and single-line truncation; selection, theme font configuration, scaling, and native heading semantics are not implemented. `Separator` has horizontal and vertical playground examples and GPUI layout tests. Unlike coss, it is decorative and has no native separator role. `Badge` has a single compact desktop size and three neutral variants; expanded status variants are M2. `Spinner` uses a native GPUI arc with animated and static playground modes; reduced motion is caller-controlled, and there is no native status role. Manual motion, accessibility, and visual baseline verification remain open.
- [ ] `Icon` abstraction + ~20 bundled icons (D3 fallback path) — **Done when:** icons are theme-coloured and optically aligned in buttons. The typed API, 20 bundled assets, themed button sizing and tint, and playground gallery are implemented; the native-window visual pass remains open.
- [ ] `Input` with placeholder, selection, clipboard, IME, focus ring — **Done when:** typing, selecting, pasting, and IME composition work in the playground on macOS. *Undo/redo and word navigation are deliberately M3 (Input hardening): Input is the hardest component in the slice and the slice should not wait on it.* The first editable implementation is in the playground. GPUI tests cover grapheme editing, drag selection, focus and clipboard behavior, horizontal caret following, and UTF-16 composition updates and commits. Native macOS IME, accessibility, and the visual pass remain unverified.
- [x] Playground shell: sidebar nav, preview pane, theme + accent switch — **Done when:** every shipped component has a story reachable without scrolling the source. GPUI interaction tests open all ten stories from the sidebar and verify theme and accent selection persist across navigation.
- [x] `examples/hello-world` consuming `orbit-ui` by **path dependency only** — **Done when:** it builds in a fresh `cargo` context with zero styling code, and `cargo tree` shows a single `gpui`. `scripts/check-path-consumer.sh` built hello-world and the Button/Card/Input example in a fresh external project and lockfile with a single GPUI 0.3.0. The same check is wired into CI.
- [x] Tests: token resolution, variant/state resolution, plus one interaction test per interactive component — **Done when:** `cargo test --workspace` green. All 46 tests passed locally, including doctests.
- [ ] `→` Tag `v0.1.0-alpha`, `CHANGELOG.md` entry — **Done when:** tagged.

### M2 — Core components

12 components, each meeting DoD: Avatar, AvatarGroup, Badge (variants), Kbd, Skeleton, EmptyState, Frame, HStack/VStack/Grid layout helpers, Label, Field, LoadingButton, SplitButton.

- [ ] All 12 implemented to the 15-point DoD in §6 — **Done when:** each of the 12 components named above meets all 15 points.
- [ ] *(repeat per component)* implemented · stories · tests · light+dark screenshots · API docs.
- [ ] Visual regression harness (screenshot capture mode + baseline dir) — **Done when:** an intentional colour change fails CI.

### M3 — Forms

- [ ] Input hardening (undo/redo, word navigation, validation, invalid state, clear button, password visibility)
- [ ] `Textarea` — **Done when:** multi-line, wrapping, and scroll behave
- [ ] `Checkbox`, `CheckboxGroup`, `Radio`, `RadioGroup`, `Switch` — **Done when:** keyboard + focus-visible correct
- [ ] `Slider`, `RangeSlider`
- [ ] `NumberField`, `OTPInput`
- [ ] `Select` — single/multi, search, groups, disabled, keyboard, collision fallback — **Done when:** fully operable without a mouse
- [ ] `Combobox` / `Autocomplete` with typeahead + empty/loading states
- [ ] `Field`/`FieldGroup`/`FormError` composition pattern
- [ ] `DatePicker`, `TimePicker` — **Done when:** keyboard-navigable calendar grid
- [ ] Accessibility pass on all form controls; document GPUI gaps honestly

### M4 — Overlays & navigation

- [ ] **Motion engine** (blocking for animated overlays, PRD §17): easing curves, interruptible + reversible transitions on gpui's `Animation`, reduced-motion switch, cleanup on unmount, OKLab colour interpolation — **Done when:** an interrupted Dialog open reverses smoothly from its current frame, reduced-motion makes every transition instant, and idle renders return to the D0 at-rest baseline once animations end.
- [ ] **Overlay manager** (blocking for everything else in M4): stacking, outside-click, Escape routing, collision/placement fallback, focus restore. As the primitives layer's second consumer, this is when `orbit_components::primitives` is extracted into the `orbit-primitives` crate (D0).
- [ ] `Dialog`, `AlertDialog` — focus trap, animations, nested overlays
- [ ] `Popover`, `HoverCard`, `Tooltip` (delay + scheduling)
- [ ] `DropdownMenu`, `ContextMenu`, `Menu`, `Submenu` — arrow keys, typeahead
- [ ] `Toast` / notification queue
- [ ] `Tabs`, `SegmentedControl`, `Accordion`, `Collapsible`
- [ ] `CommandPalette` — **Done when:** fuzzy filter + keyboard-only flow works end to end
- [ ] `Breadcrumb`, `Pagination`, `Stepper`, `Toolbar`

### M5 — Desktop & data

- [ ] `Sidebar` (+group/item), `StatusBar`, `WindowTitlebar`
- [ ] `TreeView`, `FileTree` — **Done when:** 10k nodes scroll without allocation growth
- [ ] `VirtualList`, `ScrollArea` — **Done when:** benchmarked per §27 and numbers recorded
- [ ] `Table`, `DataTable` (sort/filter/selection) on top of `VirtualList`
- [ ] `ResizablePanel`, `SplitView`, `Panel`, `WorkspaceTabs`
- [ ] `Progress`, `Meter`, `Timeline`, `StatCard`, `CodeBlock`, `Markdown`
- [ ] Performance benchmark suite (§27 list) with recorded hardware/profile

### M6 — Patterns

Six, built only from shipped components — no new primitives:

- [ ] Settings panel · [ ] Dashboard stats · [ ] Auth form · [ ] AI chat composer · [ ] File explorer · [ ] Notification centre
- [ ] Each behind a `patterns` Cargo feature

### M7 — Distribution

- [ ] `cargo package --list` + `cargo publish --dry-run` clean for every published crate
- [ ] Resolve the transitive-publishability question: verify every dependency is on crates.io (`gpui` and `gpui_platform` 0.3.0 are — confirm the rest)
- [ ] `docs.rs` build config working
- [ ] Feature-flag matrix builds: `default`, `--no-default-features`, `+charts`, `+patterns`
- [ ] Docs site `ui.orbitpi.app` (deferred from M0 per D4)
- [ ] Cross-platform builds: Windows, Linux — **Done when:** each builds *and* is smoke-tested; PRD §28 forbids claiming support on compile alone
- [ ] Release approval before any publish (PRD §35)

---

## 5. Dependency manifest

**Rule:** every crate in this table is justified by a requirement Orbit UI cannot meet otherwise. Anything not listed is not added without an ADR.

### 5.1 Foundational dependencies

| Crate | Version | Used for | Licence |
|---|---|---|---|
| `gpui` | `=0.3.0` **exact pin** | layout (taffy), text shaping, elements, events | Apache-2.0 |
| `gpui_platform` | `=0.3.0` **exact pin** | native startup, windowing and renderer via the platform backend | Apache-2.0 |
| `colorsys` | `^1.2` | OKLCH/OKLab maths, CSS colour parsing, contrast, hue/lightness manipulation | MIT |

The exact GPUI pin is deliberate: GPUI is pre-1.0 and breaks across patch releases. A caret range would mean Orbit UI compiles or doesn't depending on the day a consumer resolved their lockfile. PRD §31 requires a GPUI compatibility matrix — an exact pin is what makes that matrix meaningful.

`colorsys` has no enabled optional dependencies in the current lockfile. The workspace uses Rust 1.100.1 or later. GPUI 0.3.0 tracks stable Rust and does not compile on the previous Rust 1.94 toolchain.

### 5.2 Supporting crates — declare only what we call directly

Reuse GPUI's existing dependencies where possible. The JSON dependencies support the theme loader, and `unicode-segmentation` is used by Input. The remaining entries are either behind GPUI or candidates for later work.

| Crate | Version | Orbit UI use |
|---|---|---|
| `serde` | ^1.0.221 | theme structs |
| `serde_json` | ^1.0.144 | theme files, partial overrides |
| `unicode-segmentation` | ^1.13.3 | grapheme-aware Input movement and deletion |
| `thiserror` | ^2.0.12 | typed theme validation errors |
| `usvg` / `resvg` | 0.49.0 (transitive) | **SVG icon parsing/rendering — already how gpui draws SVG** |
| `image` | ^0.25.1 | image assets; also the dev-only pixel diff for visual regression |
| `smallvec`, `parking_lot`, `itertools`, `strum`, `schemars` | — | available if a hot path needs them; not to be used speculatively |

Two consequences worth stating plainly:

- **No icon crate is needed.** gpui parses SVG with `usvg` and rasterises with `resvg`. Orbit UI ships `.svg` assets and its own typed `IconName` enum; it does not take a dependency on any icon package.
- **Locked `usvg`/`resvg` 0.49.0 declare Apache-2.0 OR MIT.** Keep both in the M7 attribution review.

### 5.3 Deliberately not added

| Rejected | Why |
|---|---|
| **Any other colour crate** (`palette`, `oklab`, `perceive-color`) | `colorsys` covers the whole requirement list in one MIT crate. `palette` is the documented fallback only if `colorsys` falls short on gamut handling. |
| **Storing tokens as hex** | Kills perceptual state derivation and makes the neutrals impossible to warm-coordinate. Hex survives only as the JSON interchange format. |
| **Naive sRGB clamping for gamut** | Shifts hue and flattens chroma unevenly — the classic muddy-OKLCH bug. We use CSS Color 4 chroma reduction instead. |
| **Converting OKLCH→Rgba per frame** | PRD §11 forbids expensive colour maths in the render path. Resolve and cache on theme change. |
| Any icon crate (`lucide-rs`, `heroicons`, …) | `usvg` is already present; icon *assets* are a data problem, not a dependency problem. Also keeps icon licensing (D3) under our control. |
| Any animation/tween crate | gpui has `Animation` + `with_animation`. A second timing system would fight the frame loop. |
| `insta` or snapshot crates | Visual regression is PNG comparison; `image` is already there. Hand-roll the diff (~50 lines) so baselines live as images we can open and approve by eye. |
| `egui`, `iced`, `slint`, `dioxus` | Wrong renderer. Orbit UI targets GPUI only. |
| `wry`, `tao`, `webview2`, any JS runtime | Forbidden by PRD §3. |
| `serde_yaml` / `toml` for themes | PRD §11 specifies a JSON theme schema. One format, not three. |

**Dev-only / test-only:** gpui's own `test-support` feature, plus `image` for pixel diffing. Nothing else.

### 5.4 M0 dependency tasks

- [x] `→` `[workspace.dependencies]` declaring `gpui = "=0.3.0"`, `gpui_platform = "=0.3.0"`, `colorsys = "1.2"`, `serde` (derive), `serde_json` — **Done when:** `cargo tree -d` shows **one** `gpui` and one `colorsys`, and the workspace builds clean.
- [x] `crates/orbit-theme/src/lib.rs`: OKLCH token type, `to_rgba()` boundary, and CSS Color 4 gamut mapping — **Done when:** round-trip tests match published reference pairs within 1/255 per channel, and an out-of-gamut accent (C≈0.4) maps into sRGB while preserving hue within 1°. Verified against four published pairs and a high-chroma teal fixture; not a universal hue guarantee.
- [x] Automated contrast gate for shipped semantic text and required control pairs (body 4.5:1, UI/large 3:1, PRD §19) — **Done when:** a deliberately low-contrast token fails the contrast assertion, and the shipped light + dark palettes pass. The regression test rejects the old Input border; all built-ins and the playground custom accent pass at their resolved paint colors.
- [ ] Confirm icons, fonts and snapshots pull **zero** additional crates — **Done when:** `cargo tree` after the first icon lands differs from the scaffold only by our own crates.
- [ ] Fonts: bundle a system-font-fallback stack; never download at runtime (PRD §9) — **Done when:** alpha renders correctly with networking disabled.

---

## 6. Definition of done (per component)

Copied from PRD §34 and made checkable. A component is not done until every line is true.

- [ ] Compiles with zero warnings
- [ ] Public API documented (rustdoc, all public items)
- [ ] Matches approved design spec
- [ ] Required variants + sizes implemented
- [ ] Relevant states: default/hover/pressed/focused/focus-visible/disabled (+ loading/selected/invalid where applicable)
- [ ] Consumes semantic tokens — no literal colours
- [ ] Verified in light theme
- [ ] Verified in dark theme
- [ ] Verified with a custom accent
- [ ] Keyboard interaction implemented
- [ ] Accessibility implemented, or limitation documented
- [ ] Playground story exists and is functional
- [ ] Tests pass
- [ ] Visual baseline captured
- [ ] Known limitations written down

---

## 7. Progress

Updated 2026-12-11. Counts exclude the §6 DoD template, which is instantiated per component rather than ticked once.

| Milestone | Tasks | Done | % | Status |
|---|---:|---:|---:|---|
| M0 Foundation & decisions (incl. D0–D7, §5.4) | 25 | 21 | 84% | 🟡 in progress |
| M1 Vertical slice | 17 | 8 | 47% | 🟡 in progress |
| M2 Core components | 3 | 0 | 0% | ⚪ not started |
| M3 Forms | 10 | 0 | 0% | ⚪ not started |
| M4 Overlays & navigation | 9 | 0 | 0% | ⚪ not started |
| M5 Desktop & data | 7 | 0 | 0% | ⚪ not started |
| M6 Patterns | 7 | 0 | 0% | ⚪ not started |
| M7 Distribution | 7 | 0 | 0% | ⚪ not started |
| **Total** | **85** | **29** | **34%** | |

**GPUI 0.3.0 migration:** Local macOS verification on Rust 1.100.1 passed formatting, Clippy, build, all 49 tests (including doctests), rustdoc, and the fresh path-only consumer check. The playground and all four standalone probes opened windows; this was a launch smoke test, not native IME, overlay, visual baseline, or VoiceOver sign-off.

**Button and IconButton accessibility:** macOS AX inspection confirmed names, press actions on available controls, and no press action on disabled or loading controls. An AX press activated the IconButton playground sample. The GPUI tree and node tests cover naming, disabled and busy flags, and actions; VoiceOver speech remains unverified.

**Next action:** run the [M1 native sign-off](spikes/README.md#m1-native-sign-off) and record the evidence before tagging. Commit the repository guides with the updated M0 checklist when landing them.



---

## 8. Risks

| Risk | Impact | Mitigation |
|---|---|---|
| Orbit has not wired component-specific semantics to GPUI 0.3.0's AccessKit bridge | Screen-reader users cannot rely on native semantics for Orbit UI controls | Document component limits, inspect the native accessibility tree and verify with VoiceOver. Keep keyboard behavior and IME verification separate. |
| No way to capture rendered pixels, or gpui will not build/run on hosted CI | No visual regression; CI never goes green | M0 spike 3 and the CI task settle both before M1; fallbacks recorded there |
| Upstream GPUI churn breaks Orbit UI between patch releases | Constant breakage, bad for consumers | Exact pin `=0.3.0` (§5.1), document compatibility matrix, isolate contact in the primitives layer (D0) |
| Scope: the PRD catalog is ~150 components | Never ships | D1 freezes 0.1.0-alpha at 10 component entries; each later milestone is independently shippable |
| `gpui-component` (60+ components, 1M downloads) is already the incumbent | Weak differentiation | Compete on coss-style visual precision, theme engine quality, and DX — not on count |
| Icon licensing blocks bundling | Blocks icon system | D3 fallback: own SVG set + consumer icon-pack hook |
| Solo-maintainer burnout / no external consumers | Library becomes app-specific | `examples/` + external consumer test from M1 onward; Orbit Pi integrates only after M2 |
| Accessibility claims outrun reality (GPUI limits) | Reputational, and PRD forbids false claims | Document verified gaps per component; no blanket WCAG claim |

---

## 9. Explicitly out of scope (for now)

Named so they don't leak into milestones: Orbit CLI / source registry (PRD P3), charts (P3), documentation website (M7), Orbit Pi migration (after M2), Windows/Linux validation (M7), code-editor primitives, mobile.

---

## 10. Change log

| Date | Change |
|---|---|
| 2026-12-08 | Created. Verified toolchain + crate availability; recorded gpui / gpui-pre split as D0 and the `gpui-component` incumbent as a scope risk; froze 0.1.0 at ~10 components (D1). |
| 2026-12-08 | Added §5 dependency manifest (D5). Verified `gpui` 0.2.2 already ships `serde`, `serde_json`, `thiserror`, `usvg`/`resvg`, `image` — so orbit-ui adds **no** external library beyond gpui. Colour maths hand-rolled rather than taking `palette`. Noted `usvg`/`resvg` are MPL-2.0. |
| 2026-12-08 | Recounted progress against actual checkboxes (69 real tasks, 1 done); M0 now includes D0–D5 and §5.4. Earlier rows counted only prose bullets. |
| 2026-12-08 | **OKLCH promoted to a requirement (D6).** Tokens authored in OKLCH, states derived by OKLab deltas, one cached conversion boundary, CSS Color 4 gamut mapping, and a CI contrast gate. Added `colorsys` 1.2 as the second direct dependency (`palette` documented as fallback); replaced the hand-rolled-sRGB plan and its task. |
| 2026-12-08 | **PRD.md amended to match D6.** §8: OKLCH declared the canonical space, state derivation from OKLab deltas, CSS Color 4 gamut mapping required, naive clamping rejected; note added that the hex palettes are sRGB renderings of ramps and the dark neutrals compute to `C=0.000`. §11: five new capabilities, schema example now mixes `oklch()` and hex, and a paragraph fixing hex as interchange/export format with OKLCH held internally. Added a task to keep both documents in sync. |
| 2026-12-08 | Added the D0–D7 status register to §2, splitting **genuinely unknown** (D0 spike, D3 licence) from **decided, ADR pending** (D1, D2, D4, D5, D6). Added D7 Licence (dual MIT OR Apache-2.0). Fixed D3/D4 tasks that had no "Done when" — they violated this file's own rule. Total 73 real tasks. |
| 2026-12-08 | Clarified the reading rule: foundation tasks carry explicit "Done when"; M2–M7 component items inherit §6's 15-point DoD instead of restating it. Added the missing check to D2. |
| 2026-12-08 | **D0 spike run and passed.** All four probes green (IME, overlay z-order incl. escaping ancestor clips, text measurement, OKLCH absent as assumed). Recorded four hard constraints: edition 2024 mandatory, `force_width` does not clamp, `Deferred` stores no clip bounds (collision detection is ours), no idle repaint. D0 closed in substance; ADR `0001` still pending. Progress 2/73. |
| 2026-12-08 | **Review pass: gaps filled, unknowns surfaced, counts corrected.** Added M1 tasks for the PRD §11 theme engine (loader/validation/inheritance, built-ins + runtime switching + OS appearance, density) and for the primitives module; added the M4 motion engine. Primitives now live in `orbit_components::primitives` until the M4 overlay manager justifies the `orbit-primitives` crate (D0 mitigation and risks updated). Added M0 spikes 2 (accessibility) and 3 (pixel capture) and an explicit hosted-CI caveat. Input undo/redo moved from M1 to M3; M1 estimate 3 → 4 wk (total ~27). Fixed: M6 had 7 boxes counted as 2; duplicate "Next action"; "12-point" DoD references (it is 15); M2 "boxes below" that did not exist; "pin minor" vs exact pin; duplicated "Done when"; D1 count (9 components + 2 infrastructure); Button state count (7); spike to be committed under `spikes/`. Progress 2/85. |
| 2026-12-08 | **Repo + workspace scaffolded.** The repo already existed (`main` → `origin`), so §1 corrected. Added `.gitignore`, `LICENSE-MIT` + `LICENSE-APACHE`, root `Cargo.toml` (resolver 3, edition 2024, `rust-version` 1.85, exact `gpui =0.2.2`, `colorsys` 1.2, serde, serde_json), four doc-only library crates, `orbit-playground` and `hello-world` (path dep on `orbit-ui` only) each opening a window. D0 spike moved to `spikes/d0-gpui/` and rebuilt there. Verified: `cargo build --workspace` zero warnings; one `gpui` and one `colorsys` in the tree, `cargo tree -d` shows neither. Ticked git init, workspace, and §5.4 dependency tasks. D7 stays open: crates do not yet ship the licence files for `cargo package`. Progress 5/85. |
| 2026-12-08 | **Lint config + CI workflow.** Added `rustfmt.toml` (stable options, style edition 2024), `clippy.toml`, and `[workspace.lints]` (`missing_docs`, `unsafe_code = deny`, `unwrap_used`, `todo`/`unimplemented`, …) inherited by every member; levels are `warn` locally and become errors via `-D warnings` in CI. Verified: fmt check, `clippy -D warnings`, tests, and `RUSTDOCFLAGS=-D warnings` docs all pass; a probe with an undocumented `pub fn` + `unwrap()` fails clippy as intended. Added `.github/workflows/ci.yml` (macos-15 arm64, `--locked`, Metal toolchain install step). Lint task ticked; CI task stays open until a hosted run is green. Progress 6/85. |
