# Development Guide

Language: EN | [FR](DEVELOPMENT.fr.md)

Building, running and testing HeelonVault from source. For contribution rules,
see [CONTRIBUTING.md](../../CONTRIBUTING.md); for the internals,
[ARCHITECTURE.en.md](../ARCHITECTURE.en.md).

## Prerequisites

- **Rust**: install [rustup](https://rustup.rs/); the `1.101.0` toolchain pinned
  by `rust-toolchain.toml` is picked up automatically.
- **GTK4 and libadwaita development files**:
  - Ubuntu / Debian:
    `sudo apt install build-essential pkg-config libgtk-4-dev libadwaita-1-dev`
  - Fedora:
    `sudo dnf install gcc pkgconf-pkg-config gtk4-devel libadwaita-devel`
- The complete workspace is contained in this repository.

```bash
rustup toolchain install 1.101.0 --profile minimal \
  --component rustfmt --component clippy
rustc --version   # 1.101.0
```

The minimum supported Rust version remains 1.98 (`rust-version` in the
manifests). CI also checks compilation under `1.98.0` with `--locked`. The
pinned toolchain is used for development and releases; `rustup update stable`
alone does not replace it. There is no need to change the global default
compiler.

## Run in development

```bash
./scripts/run-dev.sh
```

- database: `data/heelonvault-rust-dev.db` (created on first run);
- logs: `./logs`, level `debug`.

`run-dev.sh` always sets `HEELONVAULT_DB_PATH`, `HEELONVAULT_LOG_DIR` and
`HEELONVAULT_LOG_LEVEL`, so these cannot be overridden through it. `RUST_LOG`
still wins over the level; for other paths, run the binary directly:

```bash
RUST_LOG=info,heelonvault::ui=debug ./scripts/run-dev.sh
HEELONVAULT_DB_PATH=/tmp/hv-dev.db HEELONVAULT_LOG_DIR=/tmp/hv-logs \
  cargo run -p heelonvault-app
```

## Tests

Integration tests live in `crates/heelonvault-core/tests/` and use a real SQLite
database (helpers in `tests/common/mod.rs`). `crates/heelonvault-app/tests/`
holds repository consistency checks: shared version number, and every message
key used by the UI present in both catalogs.

```bash
cargo test --workspace
cargo test -p heelonvault-core --test security_crypto       # one test file
cargo test -p heelonvault-core some_test_fn_name            # one test
```

For native GTK regression tests on Linux:

```bash
dbus-run-session -- bash scripts/run-wayland-tests.sh \
  cargo test --locked --workspace --all-features native_ -- --ignored --nocapture
```

Install `labwc`, `wlr-randr`, `wayland-utils`, `dbus-daemon` and `at-spi2-core`
for this headless runner. CI uses the same command, a private runtime directory
and a responsive Wayland compositor with a seat and a 1920×1600 output. No X
server is needed. `G_DEBUG=fatal-warnings` is mandatory; compact-width
assertions remain enabled. The simple input module isolates keyboard-routing
tests from the host IBus daemon; it does not validate IBus integration.

On Fedora with SELinux enforcing, the private `dbus-daemon` started by
`dbus-run-session` (`unconfined_dbusd_t`) can be denied running
`at-spi-bus-launcher` (`gnome_atspi_exec_t`). GTK then fails on the fatal
warning `Unable to acquire the address of the accessibility bus` before any
scenario runs. Run the script without `dbus-run-session` so GTK uses the
session bus, whose `dbus-broker` starts the accessibility bus through systemd.
The display stays private and accessibility stays enabled; do not set
`GTK_A11Y=none`:

```bash
bash scripts/run-wayland-tests.sh \
  cargo test --locked --workspace --all-features native_ -- --ignored --nocapture
```

To check
Wayland and the default renderer on a graphical session, run:

```bash
G_DEBUG=fatal-warnings GTK_IM_MODULE=simple GDK_BACKEND=wayland \
  cargo test --locked --workspace --all-features native_ -- --ignored --nocapture
```

Production input-method and rendering settings are unchanged. Wayland is the
only blocking Linux graphical certification. X11 is not certified
([known issue #76](https://github.com/ppaperso/heelonvault-core/issues/76));
reassess XWayland compatibility before the first external deployment. See
the [backend audit](GTK_BACKEND_QUALIFICATION.md). Rust/security and Windows
gates remain required.

## Quality gates (what CI enforces)

`.cargo/config.toml` sets `-D warnings` and `-D unsafe_code`; `clippy.toml` bans
`unwrap()` / `expect()`. Before pushing:

```bash
cargo fmt -p heelonvault-core -p heelonvault-app -p sqlx -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo clippy-secure
cargo test --workspace --locked
cargo semver-checks -p heelonvault-core
cargo publish --dry-run -p heelonvault-core --locked
cargo audit
cargo deny check advisories
```

Refresh the whole lockfile with plain `cargo update`. The `--workspace` option
limits updates to workspace members and leaves other locked dependencies
unchanged (see the [Cargo update documentation][cargo-update]).

[cargo-update]: https://doc.rust-lang.org/cargo/commands/cargo-update.html

When dependencies change, regenerate the SBOM and commit it (the `check-sbom` CI
job fails otherwise):

```bash
./scripts/generate-sbom.sh
```

## Release build and Linux system install

```bash
cargo build --release -p heelonvault-app
sudo ./scripts/install.sh            # see docs/UPDATE_GUIDE.en.md
# with CARGO_TARGET_DIR set:
sudo env HEELONVAULT_BINARY="$CARGO_TARGET_DIR/release/heelonvault" ./scripts/install.sh
```

Official packages (AppImage, MSI) and the SBOM are built by CI on every `vX.Y.Z`
tag: see [RELEASING.en.md](RELEASING.en.md). Windows-specific details:
[RUNBOOK_WINDOWS_PACKAGING.md](RUNBOOK_WINDOWS_PACKAGING.md).

Linux comes first, followed by Windows 11. The macOS DMG workflow is retained
but disabled, including manual runs, while the platform is paused.

## Troubleshooting

- **Rendering glitches or blank window**: force the GL renderer,
  `GSK_RENDERER=gl ./scripts/run-dev.sh`.
- **Dev database with an outdated schema**: move it aside, a fresh one is
  created on next run:
  `mv data/heelonvault-rust-dev.db data/heelonvault-rust-dev.db.bak`.
- **`pkg-config` cannot find `gtk4` or `libadwaita-1`**: the development
  packages above are missing.
- **No logs**: check `HEELONVAULT_LOG_DIR`, then run with `RUST_LOG=debug`.

## Documentation conventions

- `docs/` is published on
  [doc.heelonvault.heelonys.fr](https://doc.heelonvault.heelonys.fr);
  `docs/internal/` is not (see [README.md](README.md)).
- Bilingual documents start with `Langue : FR | [EN](…)` or
  `Language: EN | [FR](…)`: the site uses that line to detect the language.
- Do not write version numbers or "new in vX" into the documents: the changelog
  holds the history.
- A new static UI label must also be reapplied in the relevant `refresh_i18n`.
