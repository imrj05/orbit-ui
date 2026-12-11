# Working in Orbit UI

- [PRD.md](PRD.md) defines requirements. [PLAN.md](PLAN.md) defines milestone scope and verification. Read [ARCHITECTURE.md](ARCHITECTURE.md) and the relevant [decision records](docs/decisions/) before changing a crate boundary or dependency.
- Keep public APIs documented. Use semantic theme tokens instead of literal colors in components. Use the workspace GPUI pin, and use `orbit_ui::gpui` in consumers. Do not split out a new crate before a second consumer needs it.
- Keep changes scoped. Add a playground story for new components and test behavior and layout with GPUI's test harness. Use the [native capture procedure](spikes/README.md#pixel-capture--m0-spike-3) for visual baselines; headless tests do not replace them. Check [accessibility limits](docs/ACCESSIBILITY.md) before making accessibility claims.

## Run and verify

Build from the repository root on macOS with rustup and the Xcode Metal toolchain. [`rust-toolchain.toml`](rust-toolchain.toml) selects Rust 1.100.1, rustfmt, and Clippy without changing your global default. Run `cargo run -p orbit-playground` for live component stories or `cargo run -p hello-world` for the facade example. Match the [CI workflow](.github/workflows/ci.yml) before handing off:

```sh
export RUSTFLAGS="-D warnings" RUSTDOCFLAGS="-D warnings"
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo build --workspace --locked
cargo test --workspace --locked
cargo doc --workspace --no-deps --locked
```

## Tracking progress

Tick a box only when the work is done and verified. Enforce the stated “Done when” conditions for M0, M1, and §5.4. Whenever a checkbox changes, update `PLAN.md` §7 in the same commit as the work. Do not mark a phase complete while any box under it is unchecked.
