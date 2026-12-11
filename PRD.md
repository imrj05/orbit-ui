Below is a comprehensive master prompt for your coding agent to build **Orbit UI**, an independent, production-ready Rust design system inspired by [coss UI](https://coss.com/ui?utm_source=chatgpt.com).

The prompt covers architecture, visual design, component implementation, behavioral primitives, theme management, animations, documentation, testing, native playground, Cargo distribution and automated publishing.

You can provide this directly to your coding agent in an empty repository.

# Master Implementation Prompt — Orbit UI

## 1. Role and objective

Act as a principal Rust engineer, GPUI framework specialist, design system architect, and senior UI/UX engineer.

Design and implement **Orbit UI**, an independent, open-source, production-grade native UI component library for Rust applications built using GPUI.

Orbit UI must deliver the visual sophistication, consistency, composability, interaction quality, and developer experience of modern React TypeScript component libraries while remaining entirely native to Rust.

The primary visual and architectural inspiration is coss UI.

The library must eventually be installable using:

```
cargo add orbit-ui
```

Developers must be able to integrate Orbit UI into their existing GPUI applications without depending on Orbit Pi or any other application-specific code.

### Product positioning

**Orbit UI — Beautiful interfaces. Native by design.**

A composable, customizable, GPU-accelerated native component library for building modern desktop applications with Rust and GPUI.

---

## 2. Reference projects

Before writing implementation code, thoroughly inspect the following repositories, documentation, component APIs, design tokens, architectural patterns, and licensing requirements.

### Primary design reference

- [https://coss.com/ui](https://coss.com/ui)
- [https://github.com/cosscom/ui](https://github.com/cosscom/ui)

Study every available component and its variants, including:

- Visual appearance.
- Component composition.
- Border treatment.
- Typography.
- Spacing.
- Surface hierarchy.
- Shadows.
- Focus indicators.
- Interaction states.
- Animation behavior.
- Light and dark themes.
- Complex component compositions.
- Particles and reusable UI patterns.

### Native framework references

- [https://github.com/zed-industries/zed/tree/main/crates/gpui](https://github.com/zed-industries/zed/tree/main/crates/gpui)
- [https://github.com/longbridge/gpui-kit](https://github.com/longbridge/gpui-kit)
- [https://gpui-kit.com](https://gpui-kit.com)
- [https://base-ui.com](https://base-ui.com)

### Additional design references

- [https://linear.app](https://linear.app)
- [https://zed.dev](https://zed.dev)
- [https://ui.shadcn.com](https://ui.shadcn.com)
- [https://hugeicons.com](https://hugeicons.com)

Use coss UI as the primary visual authority. Other references should supplement native desktop behavior, not introduce inconsistent design languages.

Do not blindly copy existing components or simply apply new colors to GPUI Kit.

---

## 3. Mandatory engineering principles

Orbit UI must satisfy the following requirements:

- Entirely native Rust rendering.
- GPUI-based rendering and layout.
- No WebView.
- No embedded browser.
- No JavaScript runtime.
- No React runtime.
- No HTML or CSS rendering dependency.
- No mandatory network connection.
- No telemetry or analytics.
- No application-specific business logic.
- No unnecessary background processes.
- No hardcoded component colors.
- No duplicated component styling logic.
- No unnecessary runtime allocations.
- No undocumented public APIs.
- No fake or placeholder component implementations.
- No silent failure handling.
- No unsafe Rust unless technically necessary and explicitly documented.
- No proprietary dependencies that prevent open-source redistribution.

The library must prioritize correctness, maintainability, rendering performance, visual consistency, accessibility, and developer experience.

---

## 4. Research and dependency validation

Before implementation:

1. Inspect the latest stable and available GPUI revisions.
2. Inspect GPUI Kit and determine whether its headless behavioral primitives can be consumed independently.
3. Identify which primitives can be reused without importing its styled component layer.
4. Verify the licensing and redistribution terms of all dependencies.
5. Verify whether the intended dependencies are available on crates.io.
6. Verify the availability of the `orbit-ui` package name.
7. Determine the supported operating systems and minimum Rust version.
8. Identify GPUI limitations affecting accessibility, animation, text editing, overlays, and testing.
9. Ensure all workspace crates use a compatible GPUI dependency source and version.
10. Produce an architecture decision record explaining the selected foundation.

Prefer reusing proven behavioral primitives over reimplementing complex input and accessibility infrastructure.

If gpui-base is incompatible, unavailable, or unsuitable, implement an independent primitive layer.

Do not introduce an unpublishable dependency without documenting a migration or distribution strategy.

Never invent framework APIs. Verify every GPUI API against the actual dependency source.

---

## 5. Architecture

Implement a layered architecture with clear separation of responsibilities.

```
Consumer applications
        |
        v
Orbit UI public API
        |
        v
Styled components and patterns
        |
        v
Theme / Tokens / Icons / Motion
        |
        v
Headless behavioral primitives
        |
        v
GPUI rendering framework
        |
        v
Operating system
```

### Architectural requirements

- Behavioral logic must be independent of visual styling wherever practical.
- Styled components must consume semantic theme tokens.
- Components must not depend on the playground.
- Components must not depend on the documentation website.
- Higher-level patterns may depend on basic components, never the reverse.
- Avoid circular crate dependencies.
- Public APIs must remain stable when internal implementation changes.
- Platform-specific behavior must be isolated behind appropriate abstractions.
- Feature flags must control optional heavyweight functionality.

---

## 6. Repository structure

Create a Cargo workspace with the following proposed structure.

```
orbit-ui/
├── Cargo.toml
├── Cargo.lock
├── README.md
├── LICENSE
├── CHANGELOG.md
├── CONTRIBUTING.md
├── SECURITY.md
├── AGENTS.md
├── DESIGN.md
├── ARCHITECTURE.md
├── ROADMAP.md
├── rustfmt.toml
├── clippy.toml
│
├── crates/
│   ├── orbit-ui/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── prelude.rs
│   │       ├── init.rs
│   │       └── root.rs
│   │
│   ├── orbit-theme/
│   │   └── src/
│   │       ├── tokens.rs
│   │       ├── semantic.rs
│   │       ├── palette.rs
│   │       ├── typography.rs
│   │       ├── spacing.rs
│   │       ├── radius.rs
│   │       ├── elevation.rs
│   │       ├── density.rs
│   │       ├── loader.rs
│   │       └── registry.rs
│   │
│   ├── orbit-primitives/
│   │   └── src/
│   │       ├── focus/
│   │       ├── keyboard/
│   │       ├── selection/
│   │       ├── overlay/
│   │       ├── input/
│   │       └── accessibility/
│   │
│   ├── orbit-components/
│   │   └── src/
│   │       ├── button/
│   │       ├── input/
│   │       ├── card/
│   │       ├── dialog/
│   │       ├── select/
│   │       └── ...
│   │
│   ├── orbit-icons/
│   ├── orbit-motion/
│   ├── orbit-patterns/
│   └── orbit-cli/
│
├── apps/
│   └── playground/
│
├── assets/
│   ├── icons/
│   └── fonts/
│
├── themes/
│   ├── neutral-light.json
│   ├── neutral-dark.json
│   └── orbit-dark.json
│
├── examples/
│   ├── hello-world/
│   ├── settings/
│   ├── dashboard/
│   ├── authentication/
│   └── ai-workspace/
│
├── registry/
├── website/
├── docs/
│   ├── components/
│   ├── architecture/
│   └── decisions/
│
├── tests/
│   ├── integration/
│   ├── visual/
│   └── fixtures/
│
└── .github/
    ├── workflows/
    ├── ISSUE_TEMPLATE/
    └── PULL_REQUEST_TEMPLATE.md
```

Treat this structure as a target architecture. Avoid premature crate fragmentation if it increases compilation complexity without delivering meaningful separation.

The primary consumer-facing package must remain `orbit-ui`.

---

## 7. Visual design language

Implement a premium, neutral-first, modern desktop design language inspired by coss UI.

The design must feel intentional, minimal, precise, and consistent.

### Visual characteristics

- Strong but subtle component boundaries.
- Carefully balanced contrast.
- Small and consistent corner radii.
- Clear foreground and background separation.
- Restrained elevation and shadows.
- Compact desktop-oriented layouts.
- Well-defined typography hierarchy.
- Consistent icon alignment.
- Predictable interaction feedback.
- Purposeful use of accent colors.
- Visually distinct nested surfaces.
- Comfortable whitespace without excessive padding.

### Avoid

- Excessively rounded components.
- Unnecessary gradients.
- Heavy drop shadows.
- Glassmorphism as the default.
- Excessive animations.
- Oversized desktop controls.
- Excessive accent-colored surfaces.
- Inconsistent border widths.
- Low-contrast interactive elements.
- Generic Material Design styling.
- Direct imitation of browser-native controls.

### Reference fidelity process

For every coss UI component being implemented:

1. Inspect its source implementation.
2. Identify its layout and visual properties.
3. Extract its sizing and spacing relationships.
4. Identify its interaction states.
5. Translate its behavior into native GPUI.
6. Implement its styling using Orbit semantic tokens.
7. Create equivalent playground examples.
8. Compare screenshots against the reference.
9. Document deliberate desktop-specific deviations.

The objective is visual and behavioral fidelity, not literal translation of CSS into Rust.

---

## 8. Design token system

Implement a centralized, strongly typed design token architecture.

Use three token layers:

```
Primitive tokens
    -> Semantic tokens
        -> Component tokens
```

### Primitive tokens

Define:

- Neutral color scales.
- Accent color scales.
- Success color scales.
- Warning color scales.
- Error color scales.
- Information color scales.
- Typography scales.
- Spacing scales.
- Radius scales.
- Elevation scales.
- Animation durations.
- Animation easing curves.
- Opacity values.

**OKLCH is the canonical color space.** Primitive palettes, semantic tokens, and derived interaction states are authored and computed in OKLCH/OKLab, with conversion to sRGB performed once at the theme resolution boundary. Color values in this document are given as sRGB hex because that is the interchange format, not the authoring format.

Interaction states are derived, not enumerated. Hover, active, and muted variants are computed as lightness and chroma deltas in OKLab, so a custom accent color inherits consistent interaction states without a hand-authored palette. Equivalent hex values are not perceptually equivalent to equivalent OKLab deltas: the same lightness step on a neutral and on an accent is not the same visual step in sRGB.

Out-of-gamut colors must be mapped using CSS Color 4 chroma reduction. Naive per-channel clamping is not acceptable, as it shifts hue and produces uneven states across the palette.

Convert colors into GPUI-compatible values at the rendering boundary.

### Semantic color tokens

At minimum, implement:

```
background
foreground

surface
surface_hover
surface_active
surface_elevated
surface_sunken

muted
muted_foreground
subtle_foreground

border
border_subtle
border_strong
border_interactive

primary
primary_foreground
primary_hover
primary_active

secondary
secondary_foreground
secondary_hover
secondary_active

accent
accent_foreground
accent_hover
accent_active
accent_muted

focus_ring
selection
selection_foreground

success
success_foreground
success_muted

warning
warning_foreground
warning_muted

destructive
destructive_foreground
destructive_hover
destructive_muted

info
info_foreground
info_muted

overlay
shadow

disabled_background
disabled_foreground
disabled_border
```

### Initial neutral dark palette

Use these as starting values, then refine against the reference:

```
background:         #141414
foreground:         #EDEDED
surface:            #1B1B1B
surface_elevated:   #242424
surface_hover:      #292929
surface_active:     #333333
muted:              #262626
muted_foreground:   #A1A1A1
border:             #333333
border_strong:      #454545
primary:            #EDEDED
primary_foreground: #171717
accent:             #E2795B
success:            #62C987
warning:            #E5B567
destructive:        #E2726A
```

### Initial neutral light palette

```
background:         #FAFAFA
foreground:         #171717
surface:            #FFFFFF
surface_elevated:   #FFFFFF
surface_hover:      #F0F0F0
surface_active:     #E5E5E5
muted:              #F5F5F5
muted_foreground:   #737373
border:             #DEDEDE
border_strong:      #C4C4C4
primary:            #171717
primary_foreground: #FFFFFF
accent:             #E2795B
success:            #16803D
warning:            #A16207
destructive:        #B42318
```

These palettes are initial Orbit UI proposals, not exact coss UI token values. The shipped Neutral Light and Neutral Dark now use the pinned coss-derived roles documented in [design fidelity](docs/DESIGN-FIDELITY.md). The warm Orbit Dark sample in §11 remains a separate branded preset.

They are also sRGB renderings of OKLCH ramps, not the ramp definitions. The dark neutrals listed above compute to OKLCH chroma `0.000`, which is a dead neutral; the authored palette must raise chroma slightly at a warm hue so surfaces read as warm rather than grey. The listed hex values therefore describe the intended sRGB output, not the source values.

Ensure foreground colors remain readable when custom accents are applied.

---

## 9. Typography system

Implement a consistent typography scale optimized for desktop applications.

| Token | Font size | Intended usage              |
| ----- | --------- | --------------------------- |
| xs    | 11px      | Metadata and compact labels |
| sm    | 12px      | Secondary text              |
| base  | 13px      | Default desktop UI          |
| md    | 14px      | Forms and body text         |
| lg    | 16px      | Section headings            |
| xl    | 18px      | Panel headings              |
| 2xl   | 20px      | Page headings               |
| 3xl   | 24px      | Large headings              |
| 4xl   | 30px      | Display text                |

Support:

- System font fallback.
- Optional Inter integration.
- Configurable font families.
- Monospace font configuration.
- Font weight tokens.
- Line height tokens.
- Letter spacing where supported.
- Text truncation.
- Multi-line wrapping.
- Selectable text.
- Tabular numbers.
- International text rendering.
- Unicode and emoji fallback.
- Font scaling.

Never require downloading fonts at runtime.

---

## 10. Spacing, radius, and sizing

### Spacing scale

```
0:  0px
1:  4px
2:  8px
3:  12px
4:  16px
5:  20px
6:  24px
8:  32px
10: 40px
12: 48px
16: 64px
```

Allow 2px increments where necessary for compact desktop layouts.

### Radius scale

```
none: 0px
xs:   2px
sm:   4px
md:   6px
lg:   8px
xl:   12px
full: fully rounded
```

### Component sizes

| Size | Default height | Icon size |
| ---- | -------------- | --------- |
| XS   | 24px           | 12px      |
| SM   | 28px           | 14px      |
| MD   | 32px           | 16px      |
| LG   | 36px           | 18px      |
| XL   | 40px           | 20px      |

Support compact, default, and comfortable density modes.

Density must affect component dimensions, spacing, and appropriate typography without breaking layouts.

Use logical pixels and support high-DPI displays.

---

## 11. Theme engine

Implement a runtime theme engine with strongly typed tokens and JSON serialization.

Required capabilities:

- Built-in light theme.
- Built-in dark theme.
- Built-in Orbit theme.
- Automatic OS appearance detection.
- Runtime theme switching.
- Custom accent colors.
- Custom JSON theme loading.
- Theme inheritance.
- Partial theme overrides.
- Theme validation.
- Theme export and import.
- Per-window theme overrides.
- Component-specific overrides.
- Density configuration.
- Typography configuration.
- Reduced-motion settings.
- Graceful fallback for missing optional tokens.
- OKLCH color input, alongside hex.
- Perceptual derivation of interaction states from a base accent color.
- Automated contrast validation of semantic foreground/background pairs.
- Deterministic color serialization for export.

### Example theme schema

```
{
  "schema_version": 1,
  "name": "Orbit Dark",
  "appearance": "dark",
  "extends": "neutral-dark",
  "colors": {
    "background": "oklch(0.191 0.004 60)",
    "foreground": "#EDEDED",
    "surface": "oklch(0.222 0.006 60)",
    "border": "oklch(0.321 0.008 60)",
    "accent": "#E2795B"
  },
  "typography": {
    "font_family": "Inter",
    "font_size": 13
  },
  "radius": {
    "sm": 4,
    "md": 6,
    "lg": 8
  },
  "density": "default",
  "motion": {
    "enabled": true,
    "fast_ms": 100,
    "normal_ms": 160,
    "slow_ms": 240
  }
}
```

Color values may be authored as either hex or `oklch()` syntax; both are accepted on load and may be mixed within one theme. Hex is the interchange and export format, because external design tooling expects it. Colors are held internally in OKLCH, so imported hex values are converted once on load rather than used directly.

The example above mixes both syntaxes deliberately. Its neutrals are the warm, low-chroma ramps described in Section 8, so they no longer match the dead-neutral hex values listed there; those remain the sRGB target for the same surfaces.

Theme switching must not require restarting the application.

Do not parse JSON or perform expensive color calculations during every render.

Resolve, validate, and cache themes when configuration changes. Gamut mapping and state derivation are part of theme resolution, not rendering.

---

## 12. Public component API

Create an ergonomic, composable, strongly typed Rust builder API.

The API should feel as natural as modern React component composition.

### Target developer experience

```
use orbit_ui::prelude::*;

Button::new("create-session")
    .variant(ButtonVariant::Primary)
    .size(Size::Medium)
    .icon(IconName::Plus)
    .label("Create session")
    .on_click(|_, _, _| {
        println!("Create session");
    })
```

### Composable components

```
Card::new()
    .child(
        CardHeader::new()
            .title("Workspace")
            .description("Manage your preferences")
    )
    .child(
        CardContent::new()
            .child(
                Button::new("save")
                    .primary()
                    .label("Save changes")
            )
    )
```

### API conventions

Use GPUI-native conventions where appropriate:

- `IntoElement`.
- `RenderOnce`.
- `Render`.
- `Entity<T>`.
- `Context<T>`.
- `SharedString`.
- `ElementId`.
- Native event handlers.
- Native focus handles.
- Fluent builder methods.
- Type-safe enums.
- Appropriate ownership and lifetime handling.

Prefer `RenderOnce` for stateless visual components and persistent entities for components requiring durable state.

Do not introduce a React-style virtual DOM or hooks abstraction unnecessarily.

The examples define the intended API, not existing framework methods. Adjust implementation details based on verified GPUI APIs.

---

## 13. Component state architecture

Every interactive component must define its supported states.

```
Default
Hover
Pressed
Focused
Focus-visible
Disabled
Loading
Selected
Checked
Indeterminate
Invalid
Read-only
Open
Closed
```

Only expose states relevant to the component.

Support controlled and internally managed state where appropriate.

Ensure:

- Disabled components cannot trigger actions.
- Loading buttons prevent accidental duplicate submission.
- Keyboard activation matches pointer activation.
- Focus is restored after overlays close.
- Visual states are resolved consistently.
- State changes do not trigger unnecessary rendering.
- Stable element identities are maintained.

Avoid duplicating state across application and component layers.

---

## 14. Complete component catalog

Implement the following catalog in phases.

### Foundation

- Button
- IconButton
- ButtonGroup
- Badge
- Avatar
- AvatarGroup
- Card
- Frame
- Separator
- Text
- Heading
- Label
- Kbd
- Spinner
- Skeleton
- EmptyState
- AspectRatio
- HStack
- VStack
- Stack
- Grid
- Spacer
- Container

### Forms and inputs

- Input
- Textarea
- SearchInput
- PasswordInput
- NumberField
- OTPInput
- Checkbox
- CheckboxGroup
- Radio
- RadioGroup
- Switch
- Slider
- RangeSlider
- Select
- MultiSelect
- Combobox
- Autocomplete
- Field
- FieldGroup
- InputGroup
- Form
- FormError
- DatePicker
- TimePicker
- ColorPicker
- FilePicker

### Navigation

- Tabs
- SegmentedControl
- Breadcrumb
- Pagination
- NavigationMenu
- Sidebar
- SidebarGroup
- SidebarItem
- Toolbar
- CommandPalette
- Stepper
- TreeView

### Overlays

- Dialog
- AlertDialog
- Drawer
- Sheet
- Popover
- Tooltip
- DropdownMenu
- ContextMenu
- HoverCard
- Menu
- Submenu
- Toast
- NotificationCenter

### Data display

- Table
- DataTable
- VirtualList
- List
- ListItem
- Accordion
- Collapsible
- Progress
- Meter
- Calendar
- Timeline
- StatCard
- CodeBlock
- Markdown
- ScrollArea

### Desktop-specific components

- ResizablePanel
- SplitView
- WindowTitlebar
- StatusBar
- Dock
- Panel
- WorkspaceTabs
- FileTree
- ShortcutRecorder
- SearchPanel
- PropertyInspector
- SettingsGroup
- SettingsRow
- ContextualToolbar

### Optional visualization components

- LineChart
- AreaChart
- BarChart
- DonutChart
- PieChart
- Sparkline
- Heatmap
- ChartTooltip
- ChartLegend

Keep visualization functionality behind optional Cargo features.

---

## 15. Component implementation specification

Every component must include:

1. Public component API.
2. Internal rendering implementation.
3. Theme token mapping.
4. Supported variants.
5. Supported sizes.
6. Supported interaction states.
7. Keyboard behavior.
8. Accessibility behavior.
9. Playground examples.
10. Rust documentation.
11. Unit and integration tests.
12. Visual regression coverage where practical.

### Button requirements

Variants:

- Primary
- Secondary
- Outline
- Ghost
- Destructive
- Link
- Accent

Features:

- Leading icon.
- Trailing icon.
- Icon-only mode.
- Loading state.
- Disabled state.
- Full-width mode.
- Tooltip support.
- Keyboard activation.
- Focus indication.
- Button groups.
- Split buttons.

### Input requirements

Support:

- Placeholder.
- Leading and trailing icons.
- Prefix and suffix.
- Clear button.
- Password visibility.
- Read-only state.
- Disabled state.
- Invalid state.
- Validation message.
- Text selection.
- Clipboard operations.
- Undo and redo.
- Word navigation.
- Horizontal scrolling.
- Unicode.
- IME composition.
- Platform-native keyboard shortcuts.
- Context menus.

Reuse proven text editing infrastructure whenever possible.

### Dialog requirements

Support:

- Modal and non-modal behavior.
- Focus management.
- Escape-to-close.
- Configurable outside-click dismissal.
- Scrollable content.
- Header, body, and footer composition.
- Nested overlays.
- Opening and closing animations.
- Focus restoration.
- Window-relative positioning.
- Appropriate keyboard navigation.

### Select and combobox requirements

Support:

- Single and multiple selection.
- Searchable options.
- Grouped options.
- Disabled options.
- Empty state.
- Loading state.
- Keyboard navigation.
- Typeahead.
- Scrollable options.
- Virtualized large option sets.
- Overlay collision handling.
- Custom option rendering.

Do not mark a component complete until its interaction behavior is implemented and tested.

---

## 16. Layout system

Provide native layout helpers that simplify common application compositions.

Support:

- Horizontal and vertical stacks.
- Flexible alignment.
- Responsive constraints.
- Minimum and maximum dimensions.
- Overflow management.
- Scrollable regions.
- Resizable panels.
- Nested layouts.
- Content-aware sizing.
- Flexible spacers.
- Consistent gap tokens.

Prefer GPUI's existing layout capabilities rather than introducing a second layout engine.

Avoid unnecessary wrapper elements.

---

## 17. Motion and micro-interactions

Implement a centralized native motion system.

### Motion tokens

```
instant:  0ms
fast:     100ms
normal:   160ms
moderate: 200ms
slow:     240ms
```

### Default interaction behavior

| Interaction   | Duration | Behavior                 |
| ------------- | -------- | ------------------------ |
| Button hover  | 120ms    | Background interpolation |
| Button press  | 100ms    | Subtle visual feedback   |
| Input focus   | 150ms    | Focus indication         |
| Switch toggle | 160ms    | Thumb translation        |
| Dropdown      | 160ms    | Fade and translate       |
| Popover       | 160ms    | Fade and translate       |
| Dialog        | 200ms    | Fade and subtle scale    |
| Drawer        | 240ms    | Slide                    |
| Tooltip       | 120ms    | Fade                     |
| Toast         | 200ms    | Fade and translate       |
| Accordion     | 180ms    | Height interpolation     |
| Sidebar       | 220ms    | Controlled expansion     |

Use these values as initial motion specifications.

Implement:

- Easing curves.
- Interruptible animations.
- Reversible transitions.
- Reduced-motion support.
- Animation lifecycle management.
- Frame-based interpolation.
- Cleanup when components are removed.
- Theme-aware color interpolation.

Do not run continuous animation loops for inactive components.

Avoid unnecessary layout recalculation during animations.

Prioritize perceived responsiveness and stable frame timing over decorative effects.

---

## 18. Icon system

Implement an independent SVG-based icon abstraction.

Use Hugeicons as the preferred visual reference and icon family, subject to its licensing terms.

Required capabilities:

- Strongly typed icon identifiers.
- Configurable icon size.
- Configurable stroke width where supported.
- Theme-aware icon color.
- Filled and outlined variants where available.
- SVG asset registration.
- Asset caching.
- Custom application icons.
- Consistent optical alignment.
- Icon-only button accessibility labels.

Example:

```
Icon::new(IconName::Search)
    .size(IconSize::Small)
    .muted()
```

Do not redistribute premium or restricted icon assets without permission.

Provide a mechanism for consumers to supply their own icon packs.

---

## 19. Accessibility and keyboard-first design

Treat accessibility as a core engineering requirement.

Implement or integrate:

- Focus management.
- Focus-visible behavior.
- Logical tab order.
- Focus trapping.
- Focus restoration.
- Arrow-key navigation.
- Escape dismissal.
- Enter and Space activation.
- Home and End navigation.
- Typeahead selection.
- Keyboard shortcuts.
- Accessible labels.
- Accessible state descriptions.
- Screen reader semantics where supported.
- High-contrast compatibility.
- Reduced motion.
- Configurable font scaling.

Target WCAG AA contrast for applicable text and interactive controls.

Do not claim full accessibility compliance unless verified.

If GPUI does not expose a required accessibility capability, document the limitation and track it explicitly.

All major components must be usable without a mouse.

---

## 20. Overlay management

Implement a centralized per-window overlay manager.

Responsibilities:

- Dialog stacking.
- Popover positioning.
- Tooltip scheduling.
- Menu layering.
- Context menu positioning.
- Toast placement.
- Modal input blocking.
- Focus ownership.
- Outside-click handling.
- Escape-key routing.
- Nested overlay management.
- Viewport collision detection.
- Overlay cleanup.

Overlays must not be clipped by unrelated scroll containers.

Support placement options:

```
Top
Bottom
Left
Right
TopStart
TopEnd
BottomStart
BottomEnd
LeftStart
LeftEnd
RightStart
RightEnd
```

Implement automatic placement fallback when the preferred position does not fit.

---

## 21. Orbit Patterns

Create a higher-level pattern library inspired by coss UI Particles.

Patterns are reusable component compositions, not application-specific screens.

Implement:

- Authentication form.
- Settings panel.
- Account menu.
- Workspace switcher.
- Command palette layout.
- Search interface.
- Dashboard statistics.
- Notification panel.
- Empty workspace.
- Onboarding flow.
- File explorer.
- AI chat composer.
- Chat message.
- Model selector.
- Session list.
- Code review panel.
- Diff viewer.
- Activity feed.
- Application shell.
- Developer workspace.

Patterns must consume existing Orbit UI components and theme tokens.

Do not duplicate foundational component implementations.

Keep advanced patterns optional through Cargo features.

---

## 22. Native component playground

Build a standalone GPUI application named **Orbit UI Playground**.

The playground must demonstrate the actual native components, not HTML approximations.

### Layout

```
┌───────────────────────────────────────────────┐
│ Orbit UI Playground        Theme   Settings   │
├──────────────┬────────────────────────────────┤
│ Search       │ Component name                 │
│              │ Component description          │
│ Foundations  │                                │
│ Forms        │ Preview | Source | API         │
│ Navigation   │                                │
│ Overlays     │ Live component preview         │
│ Data Display │                                │
│ Patterns     │ Component properties           │
│              │                                │
│              │ Additional examples           │
└──────────────┴────────────────────────────────┘
```

### Required features

- Searchable component navigation.
- Component categories.
- Live native component previews.
- Variant selection.
- Size selection.
- State selection.
- Light and dark theme switching.
- Accent color customization.
- Density controls.
- Reduced-motion toggle.
- Custom theme import.
- Theme export.
- Copyable Rust examples.
- API property documentation.
- Keyboard navigation testing.
- Animation demonstrations.
- Responsive window resizing.
- Visual regression capture mode.
- Optional performance diagnostics.

Every component must have a dedicated playground story.

Launch the playground with a documented Cargo command.

---

## 23. Documentation website

Build a separate documentation website inspired by coss UI.

Suggested domain:

```
ui.orbitpi.app
```

The documentation website may use React, TypeScript, Next.js, Astro, or another suitable web framework.

This must not introduce a web dependency into the Rust library.

### Required pages

- Homepage.
- Introduction.
- Installation.
- Quick start.
- Architecture.
- Components.
- Patterns.
- Theme customization.
- Design tokens.
- Typography.
- Colors.
- Icons.
- Motion.
- Accessibility.
- Keyboard navigation.
- Contributing.
- Changelog.
- Migration guides.
- Playground download.
- API documentation.

### Component documentation format

Every component page must include:

- Description.
- Native screenshot or clearly labeled preview.
- Installation requirements.
- Import statement.
- Basic example.
- Variant examples.
- Size examples.
- Interaction states.
- Composition examples.
- Public API table.
- Accessibility information.
- Keyboard shortcuts.
- Theme tokens.
- Known limitations.

Generate documentation from a shared component metadata registry where practical.

Clearly distinguish web-based visual demonstrations from actual native GPUI execution.

---

## 24. Cargo distribution

Orbit UI must support normal Cargo dependency installation.

### Primary installation

```
cargo add orbit-ui
```

```
[dependencies]
orbit-ui = "0.1.0"
```

### GitHub installation

```
cargo add orbit-ui \
  --git https://github.com/imrj05/orbit-ui
```

### Versioned Git installation

```
[dependencies]
orbit-ui = {
    git = "https://github.com/imrj05/orbit-ui",
    tag = "v0.1.0"
}
```

### Public facade

The `orbit-ui` crate must re-export its supported public modules.

```
pub mod prelude;

pub use orbit_theme as theme;
pub use orbit_components as components;
pub use orbit_icons as icons;
pub use orbit_motion as motion;

pub use gpui;
```

Ensure all conditional re-exports respect Cargo feature flags.

Consumers must not need to manually install every internal crate.

### Dependency compatibility

- Use workspace-level dependency definitions.
- Ensure a compatible GPUI version and source.
- Avoid incompatible duplicate GPUI types.
- Verify dependency resolution with `cargo tree`.
- Document supported GPUI versions.
- Test installation in a separate consumer project.
- Ensure registry publication requirements are satisfied.

Do not claim crates.io readiness while required dependencies remain Git-only or otherwise unpublishable.

---

## 25. Cargo feature flags

Implement optional features to minimize compile-time and binary overhead.

Proposed features:

```
default
components
icons
motion
patterns
charts
markdown
editor
calendar
virtualization
platform-macos
platform-windows
platform-linux
```

Example:

```
[dependencies]
orbit-ui = {
    version = "0.1.0",
    default-features = false,
    features = ["components", "icons"]
}
```

Only expose feature flags that correspond to actual implementation boundaries.

Test supported feature combinations.

Ensure disabling optional features does not break public module compilation.

---

## 26. Optional source-code distribution CLI

After the core library is stable, implement an optional CLI inspired by shadcn.

Target commands:

```
cargo install orbit-cli

orbit-ui init

orbit-ui add button
orbit-ui add input
orbit-ui add dialog

orbit-ui add button card select

orbit-ui list

orbit-ui theme list
orbit-ui theme add neutral-dark

orbit-ui doctor
orbit-ui info
orbit-ui update
```

### CLI responsibilities

- Detect the Rust project.
- Inspect Cargo.toml.
- Validate GPUI compatibility.
- Initialize theme configuration.
- Resolve component dependencies.
- Install component source files.
- Register required assets.
- Update module declarations.
- Install required Cargo dependencies.
- Detect existing files.
- Prevent accidental overwrites.
- Provide dry-run support.
- Provide useful diagnostics.
- Track installed component versions.
- Support safe updates.

Use a versioned component registry with checksums and dependency metadata.

Do not silently overwrite developer modifications.

---

## 27. Performance requirements

Orbit UI must be suitable for long-running desktop applications.

Optimize:

- Render-time allocations.
- State invalidation.
- Theme lookup.
- SVG parsing.
- Asset loading.
- Text measurement.
- Layout calculations.
- Animation scheduling.
- Event subscriptions.
- Overlay lifecycle.
- Large lists and tables.

Implement virtualization for large data collections.

Avoid:

- Unnecessary entity creation.
- Repeated JSON parsing.
- Unbounded caches.
- Continuous inactive animations.
- Excessive cloning.
- Global locks in rendering paths.
- Blocking I/O on the UI thread.
- Unnecessary full-window redraws.

### Performance validation

Benchmark:

- Application startup.
- Theme switching.
- Large list scrolling.
- Table rendering.
- Opening and closing overlays.
- Rapid component interaction.
- Window resizing.
- Idle CPU usage.
- Memory growth over time.
- Rendering frame timing.

Record hardware, operating system, build profile, and test conditions.

Do not invent performance metrics or claim performance improvements without measurements.

---

## 28. Cross-platform requirements

Target:

- macOS on Apple Silicon.
- macOS on Intel where supported.
- Windows.
- Linux.

Prioritize macOS during initial development, but avoid unnecessary macOS-specific architecture.

Validate:

- DPI scaling.
- Font rendering.
- Keyboard modifiers.
- Clipboard operations.
- IME composition.
- Context menus.
- Window focus.
- OS appearance detection.
- Scroll behavior.
- Cursor behavior.
- Window resizing.
- Platform shortcuts.

Document unsupported platform features honestly.

Do not claim cross-platform support based solely on successful compilation.

---

## 29. Testing strategy

### Unit tests

Cover:

- Theme resolution.
- Token validation.
- Color conversion.
- Component variant resolution.
- Component state transitions.
- Selection behavior.
- Keyboard navigation logic.
- Overlay placement.
- Registry dependency resolution.
- CLI file handling.

### Integration tests

Cover:

- Button activation.
- Disabled behavior.
- Input editing.
- Unicode and IME handling where testable.
- Focus restoration.
- Dialog lifecycle.
- Menu navigation.
- Select behavior.
- Theme switching.
- Nested overlays.
- Component composition.
- External consumer installation.

### Visual regression tests

Capture representative component states using:

- Light theme.
- Dark theme.
- Custom accent theme.
- Compact density.
- Comfortable density.
- Different scale factors.

Compare screenshots against approved baselines.

Account for platform-specific text rendering differences.

Never automatically approve unexpected visual changes.

### Quality commands

```
cargo fmt --all --check

cargo clippy --workspace \
  --all-targets \
  -- -D warnings

cargo test --workspace

cargo doc --workspace --no-deps
```

Additionally validate supported feature combinations and platform-specific build requirements.

---

## 30. Publishing and release engineering

Prepare Orbit UI for public distribution.

### GitHub

Proposed repository:

```
https://github.com/imrj05/orbit-ui
```

Include:

- Professional README.
- Installation instructions.
- Native screenshots.
- Component catalog.
- Feature descriptions.
- License.
- Contribution guide.
- Security policy.
- Changelog.
- Supported platforms.
- Dependency compatibility matrix.

### crates.io

Prepare all publishable crates with:

- Unique package names.
- Valid version numbers.
- Package descriptions.
- Repository URLs.
- Documentation URLs.
- License metadata.
- Keywords.
- Categories.
- README files.
- Correct asset inclusion.
- Publishable dependencies.

Validate using:

```
cargo package --list
cargo publish --dry-run
```

Publish workspace crates in dependency order.

Do not publish automatically without explicit release approval.

### docs.rs

Ensure generated Rust API documentation builds successfully.

If platform-specific dependencies prevent documentation builds, implement a documented compatible documentation configuration without hiding essential public APIs.

### GitHub Actions

Create workflows for:

```
ci.yml
platform-builds.yml
visual-regression.yml
documentation.yml
release.yml
publish.yml
```

Include:

- Formatting.
- Clippy.
- Unit tests.
- Integration tests.
- Feature checks.
- Platform build matrix.
- Dependency auditing.
- Documentation generation.
- Package validation.
- Version consistency.
- Release artifacts.

Prefer trusted publishing where supported. Otherwise, use securely scoped registry credentials.

Require release approval before publishing.

Never expose credentials in logs.

---

## 31. Versioning and compatibility

Follow Semantic Versioning.

Initial development:

```
0.1.0 — Foundation and core components
0.2.0 — Forms and theme improvements
0.3.0 — Overlays and navigation
0.4.0 — Data and desktop components
0.5.0 — Patterns and advanced components
1.0.0 — Stable public API
```

Maintain:

- Changelog.
- Breaking change documentation.
- Migration guides.
- Deprecation notices.
- GPUI compatibility matrix.
- Minimum supported Rust version.
- Theme schema versions.

Do not introduce unnecessary breaking API changes.

---

## 32. Orbit Pi integration

Orbit Pi should become the first real-world consumer of Orbit UI.

However, Orbit UI must remain independent.

Requirements:

- No dependency on Orbit Pi.
- No Orbit Pi business logic.
- No hardcoded AI provider behavior.
- No session-specific assumptions in foundational components.
- No application-specific global state.

Create a separate integration example demonstrating:

- Application sidebar.
- Session list.
- AI composer.
- Model selector.
- Settings.
- Dialogs.
- Menus.
- Notifications.
- Theme switching.
- Keyboard navigation.

Validate integration with Orbit Pi's existing GPUI dependency before proposing migration.

Use incremental migration rather than replacing the entire application UI at once.

---

## 33. Implementation phases

### Phase 0 — Research and architecture

- Audit coss UI.
- Audit GPUI.
- Audit GPUI Kit.
- Verify dependency compatibility.
- Verify licensing.
- Define architecture decisions.
- Define the public API conventions.
- Establish visual reference baselines.

### Phase 1 — Foundation

- Initialize workspace.
- Implement theme engine.
- Implement design tokens.
- Implement icon abstraction.
- Implement typography.
- Implement spacing and sizing.
- Implement motion infrastructure.
- Implement root and initialization APIs.

### Phase 2 — Core components

- Button.
- IconButton.
- Badge.
- Card.
- Text.
- Heading.
- Separator.
- Avatar.
- Kbd.
- Spinner.
- Skeleton.
- EmptyState.

Create playground stories and tests alongside each implementation.

### Phase 3 — Forms

- Input.
- Textarea.
- Checkbox.
- Radio.
- Switch.
- Slider.
- Select.
- Combobox.
- Field.
- InputGroup.

### Phase 4 — Overlays and navigation

- Overlay manager.
- Dialog.
- Popover.
- Tooltip.
- DropdownMenu.
- ContextMenu.
- Toast.
- Tabs.
- Accordion.
- CommandPalette.

### Phase 5 — Desktop and data components

- Sidebar.
- Toolbar.
- TreeView.
- VirtualList.
- DataTable.
- ScrollArea.
- ResizablePanel.
- StatusBar.
- WorkspaceTabs.

### Phase 6 — Patterns

- Settings.
- Dashboard.
- Authentication.
- AI composer.
- Developer workspace.
- File explorer.
- Notification center.

### Phase 7 — Distribution

- External consumer integration tests.
- Documentation website.
- API documentation.
- Package validation.
- GitHub release configuration.
- crates.io readiness.
- First approved public release.

### Phase 8 — Advanced functionality

- Optional charts.
- Advanced text editing.
- Component source registry.
- Orbit CLI.
- Additional themes.
- Expanded platform testing.

Complete and validate each phase before expanding scope.

---

## 34. Definition of done

A component is considered complete only when:

- It compiles successfully.
- Its public API is documented.
- Its appearance matches the approved design specification.
- It supports required variants.
- It supports required sizes.
- It supports relevant interaction states.
- It consumes semantic theme tokens.
- It works in light and dark themes.
- It works with custom accent colors.
- It supports appropriate keyboard interaction.
- Its accessibility behavior is implemented or documented.
- Its playground examples are functional.
- Its tests pass.
- Its visual appearance has been reviewed.
- Its known limitations are documented.

A library release is considered complete only when:

- A separate Rust application can install it.
- The consuming application can initialize it.
- The consuming application can render its components.
- Required assets resolve correctly.
- Theme switching works.
- Dependency compatibility is verified.
- Documentation is available.
- CI checks pass.
- Package validation succeeds.
- Release approval has been obtained.

---

## 35. Agent execution rules

Work incrementally and autonomously within the approved project scope.

Before implementation:

1. Inspect the existing repository.
2. Read relevant documentation.
3. Identify existing code and dependencies.
4. Produce an implementation plan.
5. Document architectural decisions.
6. Establish acceptance criteria.

During implementation:

- Write production-quality code.
- Use verified framework APIs.
- Keep changes focused.
- Maintain consistent naming.
- Add tests alongside features.
- Run relevant validation commands.
- Fix compilation errors before proceeding.
- Avoid suppressing warnings to hide defects.
- Avoid placeholder implementations.
- Avoid unrelated refactoring.
- Preserve existing working functionality.
- Document trade-offs and limitations.

When blocked:

- Investigate the actual dependency source.
- Identify the root cause.
- Evaluate alternatives.
- Document the blocker.
- Do not fabricate an implementation or successful result.

Never publish packages, push releases, expose secrets, or perform destructive repository operations without explicit authorization.

---

## 36. Required project deliverables

Produce the following:

1. Complete Rust Cargo workspace.
2. Installable Orbit UI library.
3. Strongly typed public component API.
4. Theme engine.
5. Design token system.
6. Native component implementations.
7. Behavioral primitives.
8. Icon abstraction.
9. Motion system.
10. Native playground application.
11. Example consumer applications.
12. Component documentation.
13. Documentation website.
14. Unit and integration tests.
15. Visual regression infrastructure.
16. CI/CD workflows.
17. Package publishing configuration.
18. README.md.
19. DESIGN.md.
20. ARCHITECTURE.md.
21. AGENTS.md.
22. ROADMAP.md.
23. CONTRIBUTING.md.
24. CHANGELOG.md.
25. Licensing and dependency attribution.

---

## 37. Initial execution instruction

Begin with Phase 0.

Do not attempt to implement the entire component catalog in one pass.

First produce:

- Reference design audit.
- GPUI capability audit.
- Dependency compatibility report.
- Licensing report.
- Architecture decision records.
- Proposed workspace structure.
- Public API specification.
- Design token specification.
- Component implementation roadmap.
- Release and distribution strategy.

Then implement the smallest complete vertical slice:

1. Theme engine.
2. Semantic tokens.
3. Root initialization.
4. Typography.
5. Button.
6. Card.
7. Icon.
8. Native playground.
9. Independent consumer example.
10. Automated tests.

Validate that the consumer can install Orbit UI using a local path dependency and render the components successfully.

After the vertical slice is working, proceed through the remaining implementation phases.

The final product must be a genuinely reusable native Rust design system, not a collection of application-specific widgets or a superficial visual clone.

**Build Orbit UI as a library that other Rust developers would confidently choose for production desktop applications.**

## **Recommended final architecture**

## **What the finished ecosystem should contain**

**Orbit UI**

Installable Rust component library

cargo add orbit-ui

**Orbit UI Playground**

Native Storybook alternative with live component previews

cargo run -p orbit-playground

**Orbit CLI**

Optional shadcn-style source-code installer

cargo install orbit-cli

**Orbit UI Docs**

coss-inspired component documentation website

ui.orbitpi.app

**Orbit Themes**

Runtime-customizable JSON theme system

Light · Dark · Custom

**Orbit Patterns**

Reusable desktop application compositions

Settings · AI · Dashboard · Workspace

## **Recommended development priority**

Do not start by building 100 components. First establish the visual quality and architecture with a small set of components.

| Priority | Deliverable                           |
| -------- | ------------------------------------- |
| P0       | GPUI compatibility and architecture   |
| P0       | Design tokens and theme engine        |
| P0       | Button, Card, Input and Icon          |
| P0       | Native playground                     |
| P0       | Independent consumer application      |
| P1       | Forms and overlays                    |
| P1       | Keyboard navigation and accessibility |
| P1       | Orbit Pi integration                  |
| P2       | Documentation website                 |
| P2       | crates.io publication                 |
| P3       | Orbit CLI and source registry         |
| P3       | Advanced patterns and charts          |

The most important milestone is when you can create a completely separate Rust application, install Orbit UI as a dependency, and render a beautiful native interface without writing any custom component styling.

**Implementation assumptions:** I've selected GPUI as the rendering foundation, coss UI as the primary design reference, Hugeicons as the preferred icon family, and Cargo as the primary distribution mechanism. The prompt instructs your agent to verify package-name availability, licensing, framework APIs and dependency compatibility before implementation rather than assuming they are already resolved.