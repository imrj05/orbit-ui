# Accessibility on macOS

The original GPUI 0.2.2 audit found no element semantics API or macOS accessibility tree. GPUI 0.3.0 now has both a public semantics API and an AccessKit bridge on macOS. Orbit exposes native semantics for Button and IconButton. VoiceOver behavior is not yet verified.

## M1 component limitations

| Component | Native accessibility limitation |
|---|---|
| Button | Exposes a button role and takes its accessible name from the label, or the tooltip if no label is set. Interactive controls expose a press action. Disabled and loading controls are unavailable and expose no press action. Loading also sets AccessKit's busy flag; a VoiceOver announcement has not been verified. |
| IconButton | Same as Button; its required action description is the accessible name and the hover tooltip. |
| Input | The placeholder is drawn text, not a native label. The IME bridge exchanges text and selection with the system, but does not expose an accessible text-field role, name, value, or selection. |
| Card, CardHeader, CardContent, CardFooter | Visual layout only; no native group, section, or title/description relationship is exported. |
| Text | Orbit does not set a native static-text role. Exposure through GPUI's built-in text elements is unverified. Text is not selectable. |
| Heading | Visual heading only; no native heading role or level for screen-reader navigation. |
| Separator | Decorative and nonfocusable; no native separator role. |
| Badge | Drawn label only; no native badge text or status announcement. |
| Spinner | No native status role or loading announcement. Provide visible status text; it does not substitute for a screen-reader announcement. |
| Icon | Drawn SVG only; no native image role or label. Use a text label for meaningful actions instead of relying on the glyph alone. |

Keyboard behavior, contrast, reduced motion and visual checks remain separate from native accessibility semantics.

## Open follow-up

The macOS accessibility API exposes Button and IconButton names, enabled state, and press actions. Verify their spoken output in VoiceOver. Wire and test Input semantics separately from native IME. Verify heading navigation and loading announcements separately. Do not claim native accessibility or WCAG conformance based on the source audit.
