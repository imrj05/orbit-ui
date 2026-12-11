# coss UI fidelity and desktop deviations

Orbit uses [the coss style registry](https://github.com/cosscom/ui/blob/30e2d2bc4fdfa71087dd9d14cb309323023e7fd2/apps/ui/public/r/style.json), [font registry](https://github.com/cosscom/ui/blob/30e2d2bc4fdfa71087dd9d14cb309323023e7fd2/apps/ui/registry.json), and [component sources](https://github.com/cosscom/ui/tree/30e2d2bc4fdfa71087dd9d14cb309323023e7fd2/apps/ui/registry/default/ui) at commit `30e2d2b` as its reference. This is a native GPUI adaptation, not a pixel-for-pixel Web port.

## Aligned tokens

| Role | Neutral Light | Neutral Dark |
|---|---|---|
| Window and card | White canvas and card | coss's neutral-950/white canvas mix and lighter card mix |
| Text and primary | Neutral-800 text and primary fill; neutral-50 on primary | Neutral-100 text and primary fill; neutral-800 on primary |
| Border and field | Black at 8% for borders, 10% for field borders; white field | White at 6% for borders, 8% for field borders; low-opacity white field fill resolved over the canvas |
| Outline and tooltip | Outline uses the field border and a white fill, with a 2% neutral overlay on hover and press. Tooltip uses the card/popover surface. | Outline uses the field fill with a stronger neutral overlay on hover and press. Tooltip uses the lighter card/popover surface. |
| Sidebar | Neutral-50 with 6% black border | coss's neutral-950/white mix with 5% white border |
| Secondary and accent | Neutral 4% black overlay resolved over the canvas | Neutral 4% white overlay resolved over the canvas |

The light and dark System defaults use these palettes. **Orbit Dark** keeps the warm canvas/card/border and coral accent from the PRD sample as an opt-in branded preset. Custom accents stay supported. The JSON schema's `surface` and `border` overrides also apply to the corresponding field roles; it does not yet expose independent field or sidebar tokens.

**Typography:** `orbit_ui::init` registers embedded Inter Regular, Medium and Semibold and Geist Mono Regular with GPUI. `Root` inherits Inter for UI text and headings, with the system UI family when registration is unavailable. Apps can use `orbit_ui::MONOSPACE_FONT_FAMILY` for code. Orbit uses static TTFs, not the web registry's variable fonts or web font loader. Nothing is downloaded at runtime. The font assets have separate SIL OFL 1.1 notices: [Inter](../crates/orbit-ui/assets/fonts/inter/OFL.txt) from the [Inter project](https://github.com/rsms/inter), and [Geist Mono](../crates/orbit-ui/assets/fonts/geist-mono/OFL.txt) from the [Geist project](https://github.com/vercel/geist-font).

## Deliberate desktop deviations

| Area | Orbit choice and rationale |
|---|---|
| Contrast | Light focus uses neutral-500 rather than neutral-400. Dark muted text is raised to `#848484`. Destructive buttons choose black or white ink rather than always using white. Input uses a stronger opaque boundary and a high-contrast inverted selection; the subtle coss-style borders remain on decorative surfaces and outlined buttons. |
| Color states and surfaces | Borders retain coss opacity. Fill overlays for secondary, neutral accent, Outline, and the dark field are resolved on the canvas once. Cards, fields, tooltips and raised buttons use a subtle native drop shadow. Orbit does not reproduce the web inset highlights, backdrop layers for overlays, or CSS transitions. Where applicable, interaction fills still use OKLCH steps. Sidebar controls use shared Button ink; links use foreground unless a branded/custom accent is selected. |
| Text and Heading | Keep Orbit's nine logical-pixel sizes (11/12/13/14/16/18/20/24/30). Default UI text is 14px regular; standalone Text keeps 1.5× leading for wrap, and standalone Heading keeps 18px semibold with 1.25× leading. Component slots use coss desktop line heights. No web breakpoints or `rem` scaling. |
| Button and IconButton | Use the coss desktop heights, 8px XS and 10px standard corners, Medium (500) labels, and 12/14/14/14/16px text. Keep Orbit's size-specific icon slots and density offsets rather than web breakpoints. Orbit adds an Accent button but not destructive-outline. Keyboard navigation gets a stronger focus outline; pointer focus keeps a lighter cue. Loading uses a static mark. |
| Card family | Use 24px insets, 16px corners, a subtle shadow, an 18px semibold title and 14px regular description. Keep a consistent 16px section gap and the native Header, Content and Footer structure instead of the full coss slot system and conditional spacing. |
| Input | Default to a 30px field, 11px horizontal padding, 10px corners, and 14px regular text at 20px line height. Keep the focus border and caret for either input method; add a solid outer ring for keyboard focus without a transition. Input is single-line with a native caret/IME bridge and Orbit density offsets rather than coss's responsive variants. |
| Badge | Keep one compact 18px size and three neutral variants for alpha. The expanded status variants stay in M2. |
| Separator | One GPUI logical pixel, horizontal or row-stretching vertical. Decorative only; coss's web separator semantics are not available for the native element. |
| Icon and Spinner | Use original bundled SVGs rather than the reference's icon package. Spinner is a 16px GPUI arc with a caller-controlled static reduced-motion mode, not CSS animation. |

Native accessibility gaps are tracked in [ACCESSIBILITY.md](ACCESSIBILITY.md). These are framework limits, not substitutes for coss's semantics. Automated tests check token values, font inheritance, and contrast for required text and control cues in all three built-in palettes plus the playground custom accent. The contrast tests composite translucent tokens over their host surface, use 4.5:1 for text and 3:1 for required non-text cues, and exclude shadows, decorative separators and disabled controls. They are not a native pixel measurement or a WCAG conformance claim. Side-by-side native screenshots, visual alignment and state-by-state comparison are still open.
