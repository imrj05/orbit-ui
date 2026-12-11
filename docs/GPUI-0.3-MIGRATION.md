# Migrating a GPUI app from 0.2.2 to 0.3.0

This guide compares the official crates.io releases, not `gpui-pre` or a Zed Git snapshot. It covers the application-facing changes most likely to affect a migration, not every internal change. Orbit verified the upgrade on macOS; validate other backends on their own platforms.

## 1. Dependencies and startup

For an app that stays on macOS:

```toml
[dependencies]
gpui = "=0.3.0"
gpui_platform = { version = "=0.3.0", features = ["font-kit"] }
```

- **Use a current Rust toolchain.** Rust 1.94 fails to compile the published GPUI 0.3.0 macros. Orbit builds with Rust 1.100.1; that is a verified version, not a claim about the earliest supported compiler. Copy Orbit's [`rust-toolchain.toml`](../rust-toolchain.toml) if you want the same repository-local toolchain. GPUI tracks stable Rust without an MSRV guarantee.
- **Keep one GPUI version/source in the graph.** Update wrappers, component libraries, and standalone tools that still use 0.2.2, a Git revision, or a fork. Two versions can compile in the same build but their `Entity`, `Window`, `Element`, and other types are not interchangeable. Check `cargo tree -i gpui`; use `cargo tree -d` to find duplicates.
- **Move startup to the platform crate.** `gpui::Application::new()` → `gpui_platform::application()`; `Application::headless()` → `gpui_platform::headless()`; the free `gpui::background_executor()` → `gpui_platform::background_executor()`. For an injected backend, use `Application::with_platform(Rc<dyn Platform>)`. The `.with_assets(...)` and `.run(...)` builder calls still work.
- **Enable the macOS font backend explicitly.** `gpui/font-kit` does not enable it in 0.3.0. Only `gpui_platform/font-kit` forwards it to the macOS backend. Without it, the app can open and draw icons, boxes and underlines while **all text is invisible**. Verify `cargo tree -e features -i gpui_platform_macos` shows `gpui_platform_macos feature "font-kit"`.
- **Move backend feature flags too.** For Linux windowed support enable `gpui_platform/wayland` and/or `gpui_platform/x11` rather than relying on core defaults. For runtime Metal shader compilation, move `runtime_shaders` to `gpui_platform`; otherwise keep the Xcode Metal tools in the build environment. For native capture, check `gpui_platform/screen-capture` on your backend. The old core `macos-blade` flag is not present in 0.3.0. Core `gpui/test-support` is still useful for simulated tests; `gpui_platform/test-support` also forwards support to native backends.

### Window creation is asynchronous

`App::open_window` and `AsyncApp::open_window` now return `Task<Result<WindowHandle<V>>>`, not `Result<WindowHandle<V>>`. The builder is `'static`; move owned captures into it. Await the task before using the handle. Dropping a pending task cancels it. From a synchronous launch callback, run the await in a retained or detached GPUI task:

```rust
use gpui::{AppContext, Empty, WindowOptions};

fn main() {
    gpui_platform::application().run(|cx| {
        let opening = cx.open_window(WindowOptions::default(), |_, cx| cx.new(|_| Empty));
        cx.spawn(async move |cx| match opening.await {
            Ok(_) => cx.update(|app| app.activate(true)),
            Err(error) => {
                eprintln!("Failed to open window: {error}");
                cx.update(|app| app.quit());
            }
        })
        .detach();
    });
}
```

If startup, reopen, or session restore immediately called `WindowHandle::update`, move that work after the await. `WindowBounds::centered` also gains a first `Option<DisplayId>` argument (`None` for the default); `Bounds::centered` already had that argument.

## 2. App state, tasks, and events

| If your app uses… | Change for 0.3.0 |
|---|---|
| `AsyncApp::update`, `read_global`, `update_global`, `refresh`, `has_global` | They no longer return the old outer `Result`. Remove only that layer of `?`/`.unwrap()`; a `Result` returned by your callback stays. A released app can panic on access. `AsyncWindowContext::update` and typed window-handle calls are still fallible. |
| `AsyncApp::try_read_default_global` | Use `read_default_global`; it returns the callback's result directly. |
| Generic `C: AppContext` code | `AppContext::Result<T>` and `Flatten` are gone; app-level entity create/read/update methods return their values directly. `VisualContext` has its own result type. Custom `AppContext` impls also need `with_window`. |
| `WeakEntity::update_in` or strong `Entity::update_in` with `AsyncWindowContext` | The window follows the entity's last rendered window. Keep an explicit window handle if the original window matters, and handle failure when the window is unavailable. |
| Blocking executor helpers | Native `BackgroundExecutor::block` → `ForegroundExecutor::block_on`. `block_test` and `block_with_timeout` move to the foreground executor. `spawn_labeled`/`deprioritize` are gone; use `spawn_with_priority` when priority is what you need. Import `TaskExt` or the prelude for `detach_and_log_err`. Use `background_executor.timer(...)` in GPUI tasks/tests instead of the removed `gpui::Timer` re-export. |
| Focus methods | `handle.focus(window, cx)`; `window.focus(&handle, cx)`, `blur(cx)`, `disable_focus(cx)`, `focus_next(cx)`, and `focus_prev(cx)` all take app context. |
| `App::on_window_closed` | The callback is `\|cx, window_id\|`; use the ID for cleanup rather than trying to read the already-closed window. |
| `KeyBinding::new` or `Keystroke::parse` | Both now take `&'static str`. Use fallible `KeyBinding::load(..., cx)` for dynamic bindings or the `secondary-` modifier alias, and `Keystroke::parse_with_os(source, cx.platform_info().os)` for runtime strings or that alias. `KeyBinding::new("secondary-a", …)` **panics at startup**, even though it compiles. Explicit static `cmd-a` (Mac) or `ctrl-a` (elsewhere) also works. |
| Key display and contexts | `Keystroke::unparse(os)`, `display(os)`, `KeyContext::new_with_defaults(os)`, and `window.keystroke_text_for(action, cx)` take OS or app context. `Modifiers::secondary(cx)` and `Modifiers::secondary_key(cx)` now take app context. |
| Synthetic keyboard or exhaustive click matches | `KeyDownEvent` literals need `prefer_character_input` (`false` for ordinary shortcut tests). Match the new `ClickEvent::Touch` variant. For button activation tests, send both the key-down and matching key-up rather than a bare Enter/Space release. |
| Native menu literals | `Menu` and `OwnedMenu` add `disabled`; use `false` to preserve behavior, or construct `Menu` with `Menu::new(name).items(items)`. Verify native menu shortcuts and checkbox/disabled states where used. |
| Custom IME/text input | Existing required `EntityInputHandler` methods still work. New defaulted hooks cover paste, selection rectangles/setters, UTF-16 length, and input configuration. Recheck marked text, one-time commit, candidate-window position, and selection after the change; compilation does not verify these. |

## 3. Rendering, layout, and assets

| If your app uses… | Change for 0.3.0 |
|---|---|
| Custom `impl Element` | Remove the manual `IntoElement` impl or derive from that type; GPUI now provides a blanket impl. Keep `#[derive(IntoElement)]` on `RenderOnce` components. The core layout/prepaint/paint and `Render`/`RenderOnce` signatures remain. |
| Direct `Element` bounds on views or cached views | `Entity<T>` and `AnyView` convert to `ViewElement`, rather than implementing `Element` directly. Use `IntoElement` at the boundary or convert first. `AnyView::cached` now returns `ViewElement<AnyView>`; the old `Component<C>` wrapper is gone. |
| Flex, style helpers, and grid literals | `.flex_grow()` / `.flex_shrink()` → `.flex_grow_1()` / `.flex_shrink_1()`, or pass an explicit `f32` to the original method names. `Styled::text_style()` returns `&mut TextStyleRefinement`, no longer an optional slot. Raw grid row/column fields take `GridTemplate`; count-based builder methods remain. |
| Shadows and custom paint | Add `inset: false` to existing `BoxShadow` literals; `paint_shadows` → `paint_drop_shadows`. Use `paint_inset_shadows` after the background for inset shadows. `paint_layer` no longer takes bounds. Paths are now non-generic `Path`, and `FillOptions`/`StrokeOptions` are GPUI's types. On Apple, `paint_surface` takes a retained `CFRetained<CVPixelBuffer>`. |
| Measured layouts, overlays, and popovers | `request_measured_layout` takes `Fn`, not `FnMut`. Direct `defer_draw` adds an optional content mask after priority (`None` for no explicit mask). `Anchored::anchor` takes `Anchor`, not `Corner`. Verify placement and hit-testing near the window edges and inside scrollers. |
| Low-level text painting | `ShapedLine::paint` and `paint_background` take alignment and optional alignment width before `window`: `line.paint(origin, height, TextAlign::Left, None, window, cx)` preserves the old default. `Window::text_system()` now returns `&Rc<WindowTextSystem>` rather than `&Arc<_>`. `shape_line` itself keeps its upstream 0.2.2 signature. |
| Custom line wrapping/truncation or constructing glyph runs | `LineWrapper::wrap_line` takes `IndentAdjustment` (`SameIndent` for the prior behavior). `truncate_line` takes a run slice and `TruncateFrom`, and returns updated runs instead of mutating the input vector. `ShapedRun::glyphs` is `ShapedGlyphs`; use `ShapedGlyphs::from_vec` where appropriate. |
| Scroll handles | `uniform_list(...).track_scroll(&handle)` takes a reference. `ScrollHandle::max_offset()` returns `Point<Pixels>`, so read `.x`/`.y` instead of `.width`/`.height`. |
| Custom asset/cache plumbing | `App::fetch_asset` now returns `Option<A::Output>`: it starts loading if needed and returns the available output, not a shared task and a flag. For assets used during render, [`Window::use_asset`](https://docs.rs/gpui/0.3.0/gpui/struct.Window.html#method.use_asset) still returns `Option<A::Output>`. `AssetSource::load` and `list` are unchanged. `SvgRenderer::render_pixmap` is no longer public; use the public SVG rendering methods for your output type. |

## 4. Features you can adopt separately

- **Accessibility:** GPUI now has an AccessKit bridge on macOS and APIs such as `.role(...)`, `.aria_label(...)`, `.accessibility_id(...)`, `.on_a11y_action(...)`, and `Window::debug_a11y_tree_json()`. Use stable IDs for accessible text (`text!`, `Text::new`, or `Text::with_id`); do not assume plain string children or custom controls get the right semantics automatically. Inspect the tree and test VoiceOver before claiming support.
- **Focus and gestures:** `.focus_visible(...)` provides keyboard-specific focus styles; GPUI also tracks input modality. New touch, pressure, pinch, and pointer-capture APIs allow richer interactions. Compare hover and focus behavior before removing an app's existing tracking.
- **Visual testing:** `Window::render_to_image()` reads back the current frame on a supported native backend with test support enabled. The simulated backend needs a real renderer configured for pixel output. Ordinary `#[gpui::test]` layout and event tests still work, but are not proof of visible glyphs. For test controls that need a current rendering entity, mount a real `Render` view instead of drawing a bare element tree.
- **Layout and text:** `container_query`, aspect-ratio helpers, intrinsic grid sizing, start/middle ellipsis, font-family overrides, and public `TextLayout` APIs.
- **Views and motion:** `View`/`ViewElement` for props and entity identity, `Entity::cached`, spring animations, and repeat/step/frame-rate options for animations. Cached view sizing uses the supplied style, not child measurement.
- **Scrolling and overlays:** `ListState` tail-following, item remeasurement and uniform height hints; bottom-scroll helpers for uniform lists; anchored attachment and deferred masks.
- **Platform and developer tools:** iOS support is experimental and web runs via WebAssembly. The release adds native-view APIs, platform window/display/lifecycle hooks, system notifications, and opt-in profiling, benchmarking, and hot reload. Check the feature and backend before relying on a capability outside macOS.

## 5. Checks to run for each app

1. Check the whole graph and every app target: `cargo tree -i gpui`, `cargo check --workspace --all-targets`, then build and test with the updated lockfile. Check examples and separate workspaces too.
2. Open the app on each supported OS. **Confirm text is visible**, including custom fonts, fallback/emoji, and input placeholders. Check menus, multiple windows, reopen, and session restore.
3. Verify Tab/Shift-Tab, Enter/Space, app shortcuts, drag/scroll and overlay clipping, clipboard, and native IME if the app edits text.
4. Verify dark/light switching and recapture visual baselines at the same display scale. If you adopt AccessKit, inspect roles and names with the OS tooling and operate the UI with a screen reader.

### Sources

[GPUI 0.2.2 published source](https://docs.rs/crate/gpui/0.2.2/source/) · [GPUI 0.3.0 published source](https://docs.rs/crate/gpui/0.3.0/source/) · [0.3.0 API reference](https://docs.rs/gpui/0.3.0/gpui/) · [`gpui_platform` 0.3.0 features](https://docs.rs/crate/gpui_platform/0.3.0/features) · [GPUI accessibility guide](https://gpui.rs/docs/app/accessibility/)
