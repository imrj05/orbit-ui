# Orbit UI — Build Plan & Progress

**Status:** Phase 0 (foundation research) — in progress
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
| Does anything provide OKLCH maths? | **Yes.** `colorsys` 1.2 (MIT, deps `libm` + `serde`, 1.43M downloads). gpui exposes only `Rgba`/`Hsla` — **no OKLCH type** | Colour engine is ours to own; see [D6](#d6--colour-space-oklch-is-the-source-of-truth) |
| Can gpui do IME, overlays and text measurement? | **Yes — all three verified by spike**, 2026-12-08. See [D0 spike results](#d0-spike-results--run-2026-12-08-macos-2721-arm64-rustc-1940) | Foundation confirmed; `gpui` 0.2.2 is the build target |
| Which Rust edition must Orbit use? | **2024** — gpui 0.2.2 is edition 2024 and its examples fail to compile under 2021 | Every crate declares `edition = "2024"` |
| Is this a git repo? | **No.** Contains only `PRD.md` | Phase 0 must initialize repo + CI. |

---

## 2. Decisions to make before writing component code

These are the calls the PRD explicitly defers to research. Each gets an ADR in `docs/decisions/`.

### Status at a glance

| ID | Decision | Substance | Blocker | Closes when |
|---|---|---|---|---|
| **D0** | GPUI foundation | ✅ **`gpui` 0.2.2 — spike passed all four probes** | — | `0001` written |
| **D1** | 0.1.0 scope | Decided: ~10 components | — | `0002` written |
| **D2** | Primitive ownership | Follows from D0 | Depends on D0 | Confirmed in `0001` |
| **D3** | Icon family | Fallback decided; Hugeicons unresolved | ❓ **External fact unknown** — licence terms not read | Licence read + `0005` written |
| **D4** | Docs site timing | Decided: defer past 0.1.0 | — | Confirmed in `0002` |
| **D5** | Dependencies | Decided: `gpui` + `colorsys` | — | `0003` written |
| **D6** | OKLCH colour space | Decided by owner | — | `0004` written |
| **D7** | Licence | Recommendation: dual MIT OR Apache-2.0 | — | Licence file committed |

**One thing is still genuinely unknown: D3's licence terms.** D0's spike has run and passed (results below). Everything else is decided and only needs recording. Do not block M0 on D3 — the fallback path is already chosen.

### D0 — GPUI foundation (blocking)

**Choice:** `gpui` **0.2.2** (official) vs `gpui-pre` **0.3.16** (newer snapshot, richer neighbour ecosystem).

**Recommendation: `gpui` 0.2.2.**
- It is the officially published release channel; `gpui-pre` is a third-party snapshot that will drift and is exact-pinned by its consumers.
- Choosing `gpui-pre` to borrow gpui-kit primitives means every Orbit UI consumer must also be on that exact snapshot, which is a worse promise for a library than "we ship primitives ourselves".
- `gpui-component` already occupies the "styled layer on gpui-kit" position. Being a second styled layer on the same primitives is a weak market position.

**Consequence, accepted deliberately:** no reuse of gpui-kit's headless primitives. Orbit UI implements its own primitive layer (focus, overlay, keyboard, selection). PRD §4 explicitly permits this. Budget for it in M1/M4.

**Mitigation if wrong:** isolate all GPUI contact behind `orbit-primitives` + a thin `orbit-ui::gpui` re-export, so swapping the pinned source is a one-crate change.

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
- **The spike is throwaway** and lives outside the repo. Re-run it if the GPUI version pin changes.

- [ ] `→` `docs/decisions/0001-gpui-foundation.md` — **Done when:** decision, alternatives, and the swap-out plan are written and dated.

### D1 — Scope cut for `0.1.0-alpha`

**Recommendation: 10 components, not 150.** PRD §37 already says build the smallest vertical slice first; this makes "smallest" numeric.

`Root/init`, `ThemeProvider`, `Text`, `Heading`, `Button`, `IconButton`, `Card` (+Header/Content/Footer), `Separator`, `Badge`, `Icon`, `Input`, plus `Spinner`/`Skeleton` if cheap.

- [ ] `→` `docs/decisions/0002-release-scope.md` — **Done when:** the 0.1.0 component list is frozen and the deferred list is named.

### D2 — Primitive layer ownership

Own layer (follows from D0). Scope for alpha: focus handles/rings, keyboard activation, hover/press/disabled state resolution. **Not** in alpha: focus trap, overlay manager, virtualisation.

- [ ] Confirm alpha primitive boundary in `0001-gpui-foundation.md` — **Done when:** the alpha boundary (focus handles, keyboard activation, hover/press/disabled resolution) is listed, with focus trap / overlay manager / virtualisation named as explicitly out of alpha scope.

### D3 — Icon family

Hugeicons is the PRD's preference but is licence-restricted for redistribution.

- [ ] Read Hugeicons licence — **Done when:** we know whether assets may be bundled and redistributed, recorded in `0005-icon-strategy.md`.
- [ ] Fallback decided: ship a small hand-authored SVG set + a `register_icon_pack()` hook — **Done when:** recorded in `0005-icon-strategy.md` and alpha is provably not blocked on icon licensing.

### D4 — Docs website timing

**Recommendation: defer past 0.1.0.** Rustdoc + playground cover alpha. Website is an M7 item, matching PRD priority P2.

- [ ] Confirm in `0002-release-scope.md` — **Done when:** M7 is annotated as the docs-site milestone and no earlier milestone references the website.

### D5 — Dependency policy

**Recommendation: two external libraries — `gpui` and `colorsys`.** Everything else Orbit UI needs is already in gpui's dependency tree, so the manifest stays small and the supply-chain story stays defensible (PRD §3, §4). Full manifest and rationale: [§5](#5-dependency-manifest).

- [ ] `→` `docs/decisions/0003-dependency-policy.md` — **Done when:** the allow/deny lists in §5 are recorded with reasons.

### D6 — Colour space: OKLCH is the source of truth

**Decided (product owner, 2026-12-08): OKLCH, not hex.** This replaces the earlier hand-rolled-sRGB plan and is now a hard requirement, not a "where useful". PRD §8 and §11 were amended the same day to match, so this plan and the requirements no longer disagree.

The consequence is not just "add a colour library" — it changes what a token *is*:

- **Primitive palette is authored in OKLCH.** The neutral ramp becomes a low-chroma warm hue ramp, not pure greys — this is exactly where coss/Radix get their warmth from, and it is unreachable by hand-picking hex.
- **Semantic tokens are OKLCH, and states are derived, not enumerated.** Hover/active are L/C deltas in OKLab, so a state shift is perceptually even across every hue in the system. Hex arithmetic cannot do this: `#E2795B` lightened 8% is a different perceptual step than `#EDEDED` lightened 8%.
- **One conversion boundary.** OKLCH → sRGB → `gpui::Rgba` happens once at theme-resolve time and is cached. Never per frame (PRD §11 forbids it explicitly).
- **JSON themes accept hex *and* `oklch()`**; they serialise back to hex for interchange portability, since PRD §11's example schema is hex.

**Library: `colorsys` 1.2** — MIT, MSRV 1.85 (we have 1.94), deps `libm` + `serde`, 1.43M downloads. Chosen over `palette` 0.7.7 because `colorsys` advertises precisely our requirement list (OKLCH, CSS colour parsing, contrast, lighten/mix/rotate) in one crate, whereas `palette` is a full colour-science framework whose `default` features pull a `phf` CSS named-colour table and a derive macro we do not need. Fallback: `palette` with `default-features = false` if `colorsys` proves inadequate — recorded so the swap is a one-file change.

**What we still own:** CSS Color 4 **gamut mapping**. High-chroma OKLCH is routinely outside sRGB. Naive clamping shifts hue and produces muddy, uneven states; the spec algorithm reduces chroma until in-gamut. We implement that loop (~40 lines) on top of either library.

- [ ] `→` `docs/decisions/0004-oklch-colour-system.md` — **Done when:** token representation, conversion boundary, gamut-mapping approach, and the `colorsys`-vs-`palette` call are written down.
- [ ] Verify PRD §8 and §11 stay in sync with this decision as the theme schema evolves — **Done when:** the PRD's example schema loads as-is into `orbit-theme` in a round-trip test.

### D7 — Licence

**Recommendation: dual `MIT OR Apache-2.0`.** The Rust default, and the permissive combination that composes with both direct dependencies (gpui is Apache-2.0, colorsys is MIT). Anything more restrictive makes `cargo add orbit-ui` awkward for downstream, which contradicts PRD §3's open-source redistribution goal.

Obligation this creates, already tracked in §5.2: the M7 attribution file must list `usvg`/`resvg` (MPL-2.0) and every bundled icon's origin.

- [ ] `→` `LICENSE-MIT` + `LICENSE-APACHE`, `license` field in every crate manifest — **Done when:** `cargo package --list` shows both files in each publishable crate.

---

## 3. Milestones

Estimates assume one developer plus agent assistance, and are for code + tests + docs, not polish passes.

| # | Milestone | Exit criteria (verifiable) | Est. |
|---|---|---|---|
| **M0** | Foundation & decisions | Repo, workspace, CI green, D0–D4 written, `gpui` spike runs | 1 wk |
| **M1** | Vertical slice → `0.1.0-alpha` | Separate app does `cargo add` by path, renders themed Button/Card/Input, screenshots in light+dark | 3 wk |
| **M2** | Core components | 12 foundation components, each with 12-point DoD, visual baselines | 3 wk |
| **M3** | Forms | 10 form components incl. Select/Combobox with keyboard + typeahead | 4 wk |
| **M4** | Overlays & navigation | Overlay manager, Dialog/Popover/Tooltip/Menu/Toast, Tabs, CommandPalette | 5 wk |
| **M5** | Desktop & data | Sidebar, Toolbar, TreeView, VirtualList, DataTable, ResizablePanel | 4 wk |
| **M6** | Patterns | 6 compositions built only from shipped components | 3 wk |
| **M7** | Distribution | docs.rs builds, `cargo publish --dry-run` clean, docs site, release approved | 3 wk |

**Total to a defensible `0.5.0`: ~26 working weeks.** `1.0.0` is a stability promise on top of that, not a separate build.

---

## 4. Phase detail

### M0 — Foundation & decisions

- [x] Verify toolchain, GPUI availability, crate-name availability, competitive baseline → see [§1](#1-verified-facts-do-not-re-research)
- [ ] `→` `git init`, `.gitignore`, dual `LICENSE-MIT` + `LICENSE-APACHE` (D7) — **Done when:** first commit exists and `Cargo.toml` declares `license = "MIT OR Apache-2.0"`.
- [ ] `→` Cargo workspace: `crates/orbit-ui`, `crates/orbit-theme`, `crates/orbit-components`, `crates/orbit-icons`, `apps/playground`, `examples/hello-world` — **Done when:** `cargo build --workspace` succeeds. *Do not create `orbit-primitives`/`orbit-motion`/`orbit-patterns` yet; create when a second consumer exists (PRD §6 warns against premature fragmentation).*
- [ ] `→` Workspace lint config: `rustfmt.toml`, `clippy.toml`, `[workspace.lints]` denying warnings — **Done when:** `cargo clippy --workspace --all-targets -- -D warnings` passes on the skeleton.
- [ ] `→` `AGENTS.md`, `ARCHITECTURE.md` skeleton — **Done when:** committed.
- [ ] `→` CI: `fmt` + `clippy` + `test` + `doc` on macOS arm64 — **Done when:** green on the scaffold commit.
- [ ] D0 spike + ADRs `0001`–`0002` (D0–D2, D4) — **Done when:** every box under D0, D1, D2, D4 is ticked. — **Done when:** boxes above flipped.

### M1 — Vertical slice (`0.1.0-alpha`)

Order matters: tokens before components, components before playground, consumer test last.

- [ ] `→` Token layer: primitive → semantic, authored in **OKLCH** (D6), resolved to `gpui::Rgba` once and cached — **Done when:** no component file contains a literal hex colour (enforced by a grep test in CI), and theme switching allocates no colour maths in the render path.
- [ ] Light + dark palettes from PRD §8, re-authored as OKLCH ramps (D6), visually reviewed — **Done when:** screenshots approved, and neutrals read as warm rather than dead grey.
- [ ] Typography scale (§9) with system-font fallback — **Done when:** 9 sizes render at correct px on a real window.
- [ ] `Root`/init API: mount theme, register assets, one obviously-correct usage in docs — **Done when:** `examples/hello-world` needs ≤10 lines to show a themed Button.
- [ ] Motion constants (§17) — values only; no engine yet.
- [ ] `Button` — 7 variants × 5 sizes × 9 states; hover/press/focus/disabled verified by hand — **Done when:** playground grid shows every combination without a visual defect.
- [ ] `IconButton`, `Card` family, `Text`, `Heading`, `Separator`, `Badge`, `Spinner` — **Done when:** each meets the 12-point DoD below.
- [ ] `Icon` abstraction + ~20 bundled icons (D3 fallback path) — **Done when:** icons are theme-coloured and optically aligned in buttons.
- [ ] `Input` with placeholder, selection, clipboard, IME, focus ring — **Done when:** typing, selecting, pasting, and undo work in the playground on macOS.
- [ ] Playground shell: sidebar nav, preview pane, theme + accent switch — **Done when:** every shipped component has a story reachable without scrolling the source.
- [ ] `examples/hello-world` consuming `orbit-ui` by **path dependency only** — **Done when:** it builds in a fresh `cargo` context with zero styling code, and `cargo tree` shows a single `gpui`.
- [ ] Tests: token resolution, variant/state resolution, plus one interaction test per interactive component — **Done when:** `cargo test --workspace` green.
- [ ] `→` Tag `v0.1.0-alpha`, `CHANGELOG.md` entry — **Done when:** tagged.

### M2 — Core components

12 components, each meeting DoD: Avatar, AvatarGroup, Badge (variants), Kbd, Skeleton, EmptyState, Frame, HStack/VStack/Grid layout helpers, Label, Field, LoadingButton, SplitButton.

- [ ] All 12 implemented to the 15-point DoD in §6 — **Done when:** all 12 boxes below tick.
- [ ] *(repeat per component)* implemented · stories · tests · light+dark screenshots · API docs.
- [ ] Visual regression harness (screenshot capture mode + baseline dir) — **Done when:** an intentional colour change fails CI.

### M3 — Forms

- [ ] Input hardening (validation, invalid state, clear button, password visibility)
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

- [ ] **Overlay manager** (blocking for everything else in M4): stacking, outside-click, Escape routing, collision/placement fallback, focus restore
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
- [ ] Resolve the transitive-publishability question: verify every dependency is on crates.io (gpui 0.2.2 is — confirm the rest)
- [ ] `docs.rs` build config working
- [ ] Feature-flag matrix builds: `default`, `--no-default-features`, `+charts`, `+patterns`
- [ ] Docs site `ui.orbitpi.app` (deferred from M0 per D4)
- [ ] Cross-platform builds: Windows, Linux — **Done when:** each builds *and* is smoke-tested; PRD §28 forbids claiming support on compile alone
- [ ] Release approval before any publish (PRD §35)

---

## 5. Dependency manifest

**Rule:** every crate in this table is justified by a requirement Orbit UI cannot meet otherwise. Anything not listed is not added without an ADR.

### 5.1 Direct dependencies — exactly two

| Crate | Version | Used for | Licence |
|---|---|---|---|
| `gpui` | `=0.2.2` **exact pin** | rendering, layout (taffy), text shaping, event loop, windowing | Apache-2.0 |
| `colorsys` | `^1.2` | OKLCH/OKLab maths, CSS colour parsing, contrast, hue/lightness manipulation | MIT |

The exact GPUI pin is deliberate: GPUI is pre-1.0 and breaks across patch releases. A caret range would mean Orbit UI compiles or doesn't depending on the day a consumer resolved their lockfile. PRD §31 requires a GPUI compatibility matrix — an exact pin is what makes that matrix meaningful.

`colorsys` pulls only `libm` and `serde`, so the transitive footprint is ~2 crates on top of a tree that already contains `serde`.

### 5.2 Already inside gpui's tree — reuse, declare only what we call directly

Verified from `gpui` 0.2.2's own manifest. **These are not new dependencies**; adding them explicitly just stops us relying on transitive resolution.

| Crate | Version in gpui | Orbit UI uses it for |
|---|---|---|
| `serde` | ^1.0.221 | theme structs |
| `serde_json` | ^1.0.144 | theme files, partial overrides |
| `thiserror` | ^2.0.12 | theme validation errors |
| `usvg` / `resvg` | ^0.45 | **SVG icon parsing/rendering — already how gpui draws SVG** |
| `image` | ^0.25.1 | image assets; also the dev-only pixel diff for visual regression |
| `smallvec`, `parking_lot`, `itertools`, `strum`, `schemars` | — | available if a hot path needs them; not to be used speculatively |

Two consequences worth stating plainly:

- **No icon crate is needed.** gpui parses SVG with `usvg` and rasterises with `resvg`. Orbit UI ships `.svg` assets and its own typed `IconName` enum; it does not take a dependency on any icon package.
- **`usvg`/`resvg` are MPL-2.0** (file-level copyleft). Fine to link against unmodified, and we never vendor them — but it must appear in the attribution file that M7 requires. Recorded here so it isn't discovered at release time.

### 5.3 Deliberately not added

| Rejected | Why |
|---|---|
| **Any other colour crate** (`palette`, `oklab`, `perceive-color`) | `colorsys` covers the whole requirement list in one MIT crate with two tiny deps. `palette` is the documented fallback only if `colorsys` falls short on gamut handling. |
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

- [ ] `→` `[workspace.dependencies]` declaring `gpui = "=0.2.2"`, `colorsys = "1.2"`, `serde` (derive), `serde_json` — **Done when:** `cargo tree -d` shows **one** `gpui` and one `colorsys`, and the workspace builds clean.
- [ ] `orbit-theme/src/colour.rs`: OKLCH token type, `to_rgba()` boundary, and CSS Color 4 gamut mapping — **Done when:** round-trip tests match published reference pairs within 1/255 per channel, and an out-of-gamut accent (C≈0.4) maps into sRGB while preserving hue within 1°.
- [ ] Automated contrast gate over every semantic pair (body 4.5:1, UI/large 3:1, PRD §19) — **Done when:** a deliberately low-contrast token fails `cargo test`, and the shipped light + dark palettes pass.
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

Updated 2026-12-08. Counts exclude the §6 DoD template, which is instantiated per component rather than ticked once.

| Milestone | Tasks | Done | % | Status |
|---|---:|---:|---:|---|
| M0 Foundation & decisions (incl. D0–D7, §5.4) | 23 | 2 | 9% | 🟡 in progress |
| M1 Vertical slice | 13 | 0 | 0% | ⚪ not started |
| M2 Core components | 3 | 0 | 0% | ⚪ not started |
| M3 Forms | 10 | 0 | 0% | ⚪ not started |
| M4 Overlays & navigation | 8 | 0 | 0% | ⚪ not started |
| M5 Desktop & data | 7 | 0 | 0% | ⚪ not started |
| M6 Patterns | 2 | 0 | 0% | ⚪ not started |
| M7 Distribution | 7 | 0 | 0% | ⚪ not started |
| **Total** | **73** | **2** | **3%** | |

**Next action:** write ADRs `0001`–`0004`, then scaffold the workspace (edition 2024). D0 is settled; nothing on the critical path is unknown anymore.

**Next action:** D0 spike — build a window against `gpui` 0.2.2 on this machine, probing the four things gpui could fail at: text input/IME, overlay z-order, text measurement, and whether it exposes an OKLCH colour type (confirmed: it does not — D6 stands).



---

## 8. Risks

| Risk | Impact | Mitigation |
|---|---|---|
| `gpui` 0.2.2 lacks APIs Orbit UI needs (IME, accessibility, overlay z-order, text measurement) | Blocks Input/overlays — the two hardest areas | D0 spike probes exactly these; if fatal, fall back to `gpui-pre` before any component exists |
| Upstream GPUI churn breaks Orbit UI between minors | Constant breakage, bad for consumers | Pin minor, document compatibility matrix, isolate contact in `orbit-primitives` |
| Scope: the PRD catalog is ~150 components | Never ships | D1 freezes 0.1.0 at 10; each later milestone is independently shippable |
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
