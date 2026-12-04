# Contributing to TIU Astro Magnification

Bug reports, ideas, corrections of astronomical data and code are welcome. You can write in **English or German**.

## Development setup

You need [Rust](https://rustup.rs) (the version is pinned in `rust-toolchain.toml`). On Linux the desktop app needs:

```bash
sudo apt-get install -y libxkbcommon-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev
```

```bash
cargo run --release -p tiu-astro-magnification-gui           # desktop app
cargo run --release -p tiu-astro-magnification-cli -- calc   # command line
```

## Before you open a pull request

```bash
cargo fmt --all
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace
cargo deny check
```

Guidelines:

- Keep changes focused: one topic per pull request.
- Pure Rust, few dependencies. Please open an issue before adding a crate.
- Add a test for new behavior or a fixed bug.
- Name the source of astronomical or sensor data.
- User-facing text in the desktop app uses `l.t("Deutsch", "English")`.
- After changing dependencies, run `scripts/licenses.sh`.

## Project layout

| Crate | Purpose |
|---|---|
| `tiu-astro-magnification-core` | sensors, objects, optics, video formats, calculation |
| `tiu-astro-magnification-cli` | command line tool `tiu-astro-magnification` |
| `tiu-astro-magnification-gui` | desktop app (egui) |

Design decisions are documented in [PLAN.md](PLAN.md) (German) and `docs/adr/`.

## License of contributions

Unless you state otherwise, any contribution you submit is dual-licensed under MIT OR Apache-2.0, like the project itself, without additional terms.

## Code of conduct

Please be kind and constructive. See [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md).
