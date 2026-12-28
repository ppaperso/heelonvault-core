# Project Architecture

Language: EN | [FR](ARCHITECTURE.md)

This document describes how HeelonVault works internally: code layout, startup,
key model and runtime security guarantees. It is written for security reviewers,
administrators and contributors. To install or use the application, see
[QUICKSTART.md](QUICKSTART.md) and [USER_GUIDE.en.md](USER_GUIDE.en.md).

## Overview

HeelonVault is a **local-first** desktop application written in Rust:

- UI: GTK4 + libadwaita;
- storage: local SQLite, schema versioned by SQLx migrations applied at startup;
- encryption: application-side AES-256-GCM, Argon2id key derivation;
- shipped platforms: Linux x86_64 (AppImage), macOS Apple Silicon (DMG), Windows
  x64 (MSI);
- toolchain: Rust (pinned by `rust-toolchain.toml`, minimum supported version
  declared in Cargo manifests), 2024 edition.

No server is required: secrets never leave the machine.

### Local diagnostics and the optional network boundary

Release discovery (`heelonvault-app::ui::updates`) is a separate network
boundary, independent of sessions and licenses: one HTTPS request to
`api.github.com/repos/ppaperso/heelonvault-core/releases/latest`, without tokens
or vault data. Consent, last attempt time and latest known stable tag are stored
in `update_preferences.json` in the UI configuration directory of each
operating-system user. Missing or corrupt consent prevents automatic checks;
read/write errors are visible. At startup a 24-hour budget is checked before
launching on Tokio; manual checks bypass that budget. Concurrent checks are
coalesced and disabling checks aborts the in-flight request. The client rejects
redirects and limits connection time to 4 seconds, total request time to 8
seconds and the body to 64 KiB. Only stable semver tags are accepted;
release/download links are built on the official repository, ignoring URLs and
text supplied in the response. No automatic download or installation takes
place.

The security center runs in a background worker using the UI-independent
`services::security_center` module. It opens only accessible vaults, fetches
encrypted items once per vault and decrypts only password payloads to derive
strength and reuse findings. Password fingerprints are worker-local, zeroized on
drop and never included in reports. Reports contain identifiers, display
metadata and typed findings; they are not persisted. The clock is supplied to
the engine, with an inclusive 30-day expiration window. Cancellation is checked
between operations. Session lock invalidates results and clears the
center/editor; a result arriving after lock cannot repopulate the view.

Core remains network-free, enforced by the privacy tests. URL syntax checks are
local. The unpublished `heelonvault-url-check` workspace crate is a separate
network boundary, invoked by the editor only after consent for that individual
check. It receives only the technical origin, never vault keys, passwords or the
URL path/query. Public IP filtering, validation of every DNS answer, connection
to the validated IP and bounded TLS handshakes limit unintended internal-network
access. TLS uses bundled WebPKI roots; no custom CA override, HTTP request,
redirect, browser content or reputation service is involved. Dropping the check
prevents further connection/handshake work; an already-started OS DNS lookup can
finish in Tokio's blocking pool and its result is discarded.

Online checks reveal at least the hostname and client IP to the
resolver/destination. They do not change the offline behavior of the vault or
its backup format. A valid TLS certificate does not prove site ownership
legitimacy or safety.

## Logical Layers

```text
UI (gtk4/libadwaita)
  -> Business services
    -> Repositories (SQLx)
      -> SQLite + migrations
```

## Code Layout

```text
heelonvault-core/
├── crates/
│   ├── heelonvault-core/        # Public library (crates.io): models, repositories,
│   │                            # services, i18n, errors — no UI, no licensing
│   ├── heelonvault-url-check/   # Unpublished, isolated consent-based DNS/TLS checker
│   ├── heelonvault-app/         # GTK4 binary
│   │   ├── src/                 # main.rs (composition root), ui/ (windows,
│   │   │                        # dialogs, widgets)
│   │   ├── migrations/          # SQL migrations applied at startup
│   │   ├── assets/              # Embedded CSS, icons, images (GResource)
│   │   └── wix/                 # Windows installer definition (MSI)
│   └── sqlx-shim/               # Local SQLx shim
├── linux/  macos/               # AppImage launcher and macOS bundle files
├── scripts/                     # Dev launcher, Linux system install, SBOM
├── docs/                        # Published documentation (docs/internal/: maintainers)
├── Cargo.toml                   # Workspace
├── clippy.toml                  # Security Clippy policy
└── rust-toolchain.toml          # Pinned toolchain
```

- `heelonvault-core` holds everything that depends neither on the UI nor on
  licensing. It never initializes a `tracing` subscriber.
- `heelonvault-app` assembles the local services and the GTK interface.

## Startup Flow

1. `main.rs` sets the GTK rendering variables (including `GSK_RENDERER`)
   **before** starting Tokio.
2. Tokio runtime and logging are initialized.
3. The SQLite database is opened (path resolved as described in [Data
   Paths](#data-paths)).
4. SQL migrations are applied. The directory is looked up in this order:
   `HEELONVAULT_MIGRATIONS_DIR`, next to the executable, then the current
   directory. The AppImage, DMG and MSI packages point this variable at their
   bundled migrations.
5. Repositories and services are built.
6. First run: setup wizard. Otherwise: sign-in screen, then main window.

### End of the setup wizard

A successful first-run setup does **not** open a session. `bootstrap_flow.rs`
wipes the account key (drop of `BootstrapResult`), sets the flag shared with the
`close_request` handler (otherwise closing would be treated as a cancellation
and quit the app), closes the wizard, then calls
`on_bootstrap_completed(username)`. `main.rs` switches back to sign-in mode and
shows a regular `LoginDialog`, on which `show_account_created()` pre-fills the
username.

## Key Model

- **Account key** (`services/account_key.rs`): a random 32-byte key that wraps
  every vault key of an account. It is only stored encrypted:
  - under the master password (password envelope, `auth_service`);
  - under the 24-word recovery phrase (domain-separated derivation).
- **Vault keys**: one per vault, wrapped by the owner's account key and, for a
  shared vault, by each member's.
- **Secrets**: AES-256-GCM encrypted under their vault key.

### Binding of encrypted values

Every encrypted value of the database is authenticated together with the place
it was written for (`services::aad`). There is no way to encrypt without a
context (`AadContext`). The associated data is, in this order:

```text
len || "heelonvault-sqlite"
version (1 byte)
len || table
len || column            (for a sealed field: metadata_json/<JSON key>)
len || record id         (16 bytes)
len || scope             (kind: 0 none, 1 account, 2 vault; then 16-byte id)
```

Each `len` is a 32-bit big-endian integer, so two different contexts never give
the same bytes. The stored value is
`"HVRB" || version || nonce (12) || ciphertext and tag`.

<!-- markdownlint-disable MD013 -->

| Value | Record | Scope |
| ----- | ------ | ----- |
| `users`: `password_envelope`, `recovery_key_envelope`, `recovery_phrase_envelope`, `totp_secret` | account | none |
| `vaults.vault_key_envelope` | vault | owner |
| `vault_key_shares.key_envelope` | vault | recipient |
| `secret_items`: `secret_blob`, `file_blob_ref`, `ssh_passphrase_sealed`, `totp_sealed` | secret | vault |
| `password_history.encrypted_secret_blob` | secret | vault |

<!-- markdownlint-enable MD013 -->

The password and recovery-key envelopes keep their own layout, with a version
byte, and use the same associated data. A recovery-key envelope at format v1
stays readable with the phrase, but is only converted to the bound format when
the phrase is typed again: reset through the recovery flow, or backup export
after the phrase is verified.

- **Older values** carry no context. The first sign-in binds them
  (`services::record_binding`), one transaction per vault, trash and history
  included, then writes a password envelope of version 3. That version means
  every value is bound: a value without the marker is then refused, never read
  the older way. If a vault does not open, the account keeps its version 2
  envelope and the migration is tried again at the next sign-in.
- **Legacy account of a multi-account database**: an account still at the
  legacy format (master key derived from the password) in a database that holds
  several accounts keeps its envelope, at sign-in and at password change alike.
  A legacy envelope cannot record that the binding is done: its values are
  bound and re-checked at every sign-in. Moving to an account key at the first
  sign-in only happens when the account is the only one in the database.
- **Backup files** use other associated data under other keys: the header of the
  file for the content of `.hvb` and `.hvba`, a label and the account for the
  data key of `.hvba`. None of them can equal that of a database value, which
  always starts with a zero byte.
- **Password history**: the associated data of
  `password_history.encrypted_secret_blob` binds the value to the secret, not
  to the history row: entries of the same secret are interchangeable and their
  order is not authenticated.
- **Limits**: a swap made before the migration cannot be detected, nor can the
  replacement of the whole database by an older copy. Reinjecting an older
  version 2 password envelope reopens the migration at the next sign-in and
  makes the unbound values put back readable again: anyone who can write to the
  local database file can restore an earlier state, as by replacing the whole
  database.

Consequences:

- **Master password change** (`UserService::change_master_password`): the
  account key does not change, only the password envelope is rewritten. Vaults
  and secrets are not re-encrypted. An older account (pre-account-key format) is
  migrated during this change: vault keys, TOTP secret and recovery material are
  rewrapped in a single transaction (`rekey_service.rs`).
- **Recovery**: the recovery phrase reopens the account key and lets the user
  set a new password without losing any vault (`recovery_service.rs`,
  `login_dialog/restore_flow.rs`). A stored verifier checks the phrase without
  keeping it.

## Main UI View

The main window uses a root `GtkStack` to avoid modal dialogs for the most
frequent flows:

- `entries_view`: main secret list;
- `secret_editor_view`: inline create / edit;
- `profile_view`: `Profile & Security` page.

The sidebar stays visible during profile and edit operations. The profile badge
opens a read-only popover with recent sign-in history.

### Secret display: cards or list

`entries_view` relies on a single `GtkFlowBox` (`secret_flow`) whatever the
display mode (`SecretViewMode::Grid` / `List`, defined in
`ui/view_preferences.rs`):

- `center::apply_view_mode_to_flow` configures the container (multi-column grid,
  or one full-width column + `main-secret-list` CSS class);
- `SecretCard::new(data, mode)` builds a card or a compact row from the same
  building blocks (title, badges, actions), keeping the same action buttons;
- the current mode lives in `FilterRuntime::view_mode`; the toggle
  (`events::setup_view_mode_handlers`) persists the choice then rebuilds the
  widgets from the last load (`SecretListCallbacks::rerender`), with no query
  and no decryption. A full reload only happens when nothing has been loaded
  yet.

Filtering, sorting, search, counters and keyboard shortcuts are therefore
mode-independent. The choice is persisted per installation in
`ui_view_preferences.json` (same directory as `ui_main_window_state.json`).

### Secret list: no plaintext value in the UI

`window/refresh.rs` builds a single `SecretFlowContext` shared by two callbacks
(`SecretListCallbacks`): `reload` (database) and `rerender` (widgets only).
`secret_flow.rs` works in three stages:

1. **Load** (`refresh_secret_flow`, worker thread): for each secret,
   `get_secret()` decrypts the value, from which only `has_secret`, `is_weak`
   and a SHA-256 fingerprint are derived; the plaintext stays in the service's
   `SecretBox` (wiped on drop). `finalize_rows` flags duplicates then drops the
   fingerprints **inside the loader thread**. The master key copy handed over is
   a `Zeroizing<Vec<u8>>`.
2. **Render** (`render_secret_rows`): builds cards or rows from `LoadedSecrets`
   (metadata + live usage counters, `Rc<Cell<u32>>`), kept in the context for
   `rerender`.
3. **On-demand copy** (`PasswordCopier::copy`): snapshot of the session key
   (refused when locked), `open_vault_for_user` (re-checks access — a revoked
   share can no longer be copied), `get_secret`, copy through
   `sensitive_clipboard`, then wipe. The button is disabled and an `in_flight`
   flag blocks re-entry (`Ctrl+C` emits `clicked` even on an insensitive
   button).

Invariant: `SecretRowView` / `SecretRowData` **never** hold a secret value.
Login and URL are not encrypted (`metadata_json`) and can therefore be copied
directly. The per-copy overhead (a few SQLite queries + one AES decryption) is
imperceptible.

Only two secret values are kept in `metadata_json`, always **sealed**
(AES-256-GCM under the vault key, module `services::sealed_field`):

- an SSH key passphrase (key `ssh_passphrase_sealed`, module
  `services::ssh_passphrase`). `SecretService` refuses any write of the legacy
  clear key `ssh_passphrase`, and legacy clear values are sealed right after
  unlock;
- a site TOTP configuration attached to a password (key `totp_sealed`,
  normalized `otpauth://` URI, module `services::totp_entry`). The list reads
  only the period and digit count, kept in clear (`totp_period`,
  `totp_digits`), to animate the countdown; the code is computed on demand on
  a worker thread, after the vault is reopened, then shown until it expires or
  copied through `copy_sensitive`.

A move between vaults re-seals these values in the same write as the encrypted
value, refused if the metadata changed since it was read.

Known limitation: `get_secret()` re-reads each secret from the database although
`list_by_vault()` just loaded it (N+1 queries). Fixing it needs a new method on
the public `SecretService` trait of `heelonvault-core`: deferred to a dedicated
change.

### Clipboard exposure indicator

`ui/sensitive_clipboard.rs` publishes an `Exposure` (`Idle`, `Decrypting`,
`InClipboard { kind, copied_at, expires_at }`) on every change: copy
(`copy_sensitive(text, SensitiveKind, delay)`), expiry, `clear_now()`, clipboard
replaced by another application (`changed` signal with `is_local() == false`:
the value is wiped at once, leaving the new content alone), and decryption in
flight (`begin_decrypting()` returns an RAII guard held by `PasswordCopier`).

- `subscribe()` calls the listener at once, then on every change, until it
  returns `ControlFlow::Break`. Notifications are emitted **after** the internal
  state is released (a listener may call back `clear_now()`), and subscriptions
  made during a notification are kept.
- `ui/widgets/clipboard_indicator.rs`: header bar button (icon + ring drawn with
  cairo in a `DrawingArea`). It only holds weak references, so the subscription
  ends with the main window rebuilt at each sign-in. The ring is animated (tick
  callback) only while something is exposed; idle, it costs nothing. Clicking
  calls `clear_now()`.
- Labels only claim what the application controls: never "no secret in memory".

## Runtime Session and Security

### PIN Quick-Unlock

- `pin_cache_service`: in-memory cache of the master key, protected by Argon2id
  (8 MiB, t=3) + AES-256-GCM, **never persisted to disk**.
- `pin_setup_dialog`: enable / disable from the profile (4 to 8 digits).
- `pin_unlock_dialog`: PIN entry when unlocking after auto-lock.
- Safeguards: 3 attempts per cache, hard 12 h expiry, bound to `user_id`, random
  AES-GCM nonce per activation, `zeroize` wipe on `Drop`.
- PIN badge in the title bar with a session timer (nominal, warning, critical).

### Brute-force protection

- Per username: progressive delay between failed sign-ins.
- TOTP: a valid code cannot be replayed immediately.

### End of session

- Closing the main window and auto-lock both trigger a clean logout back to the
  sign-in screen (or to PIN unlock when enabled).
- Sign-in history is stored in `login_history`.

### Memory hardening

- Keys travel in types that wipe themselves on drop (`SecretBox`, `Zeroizing`).
  `try_pin_unlock` returns a `Zeroizing<Vec<u8>>`; the unlock callback receives
  `Option<Zeroizing<Vec<u8>>>`.
- `clippy.toml` bans `unwrap()` / `expect()` on `Result` and `Option`: a panic
  must not be able to expose sensitive data in an error message.
- `.cargo/config.toml` enforces `-D warnings` and `-D unsafe_code` across the
  workspace.

## CSV Import

- 3-phase UI: preview, progress (`import_progress_dialog`), final summary.
- Row-by-row, error-tolerant processing with an aggregated report (imported,
  failed, per-row details).
- Rejected rows are written to `csv_import_rejects_*.txt` in the log directory.

## Search

Indexed fields: title, login, email, URL, notes, category, tags, secret type.

- case / accent normalization (Unicode);
- field-scoped syntax (`email:`, `tag:`, `type:`…), `field: value` equals
  `field:value`;
- light typo tolerance for long enough terms;
- search bar at the top of the secrets panel, with a **This vault | All
  vaults** scope switch: search the active vault or every accessible vault.

## Data Paths

The database path can always be forced with `HEELONVAULT_DB_PATH`, the log
directory with `HEELONVAULT_LOG_DIR`. Without them:

<!-- markdownlint-disable MD013 -->

| Installation | Database | Logs |
| ------------ | -------- | ---- |
| Windows (MSI) | `%LOCALAPPDATA%\Heelonys\HeelonVault\data\heelonvault\data\heelonvault-rust.db` | `…\heelonvault\logs\` |
| macOS (DMG) | `~/Library/Application Support/fr.Heelonys.HeelonVault/heelonvault/data/heelonvault-rust.db` | `…/heelonvault/logs/` |
| Linux (AppImage, "Personal" system install) | `~/.local/share/heelonvault/heelonvault-rust.db` | `~/.local/state/heelonvault/logs/` |
| Linux ("Enterprise" system install) | `/var/lib/heelonvault/heelonvault-rust.db` | `/var/log/heelonvault/` |
| Development (`scripts/run-dev.sh`) | `data/heelonvault-rust-dev.db` | `./logs/` |

<!-- markdownlint-enable MD013 -->

On Linux, the launchers (the AppImage's AppRun, the system install's `run.sh`)
set these variables; on Windows and macOS the application applies these defaults
itself.

## Logs

- Daily rotation via `tracing-appender`; JSON files `heelonvault_YYYYMMDD.log`.
- Level: `RUST_LOG` (takes priority), else `HEELONVAULT_LOG_LEVEL`. Default:
  `info` for a release build, `debug` for a development build. Sensitive modules
  (crypto, secrets, authentication, vaults) stay capped at `warn` unless
  explicitly named in the filter.
- Logs contain no secret value (enforced by the `privacy_no_secret_in_logs` test
  suite).

## Supply Chain

- **Zero-warning** policy: `cargo audit` and `cargo deny check` must be clean
  before any merge, with no permanent exception.
- CycloneDX SBOM of the shipped binary, published and attested with every
  release: see [SECURITY.md](../SECURITY.md#13-supply-chain-security-and-sbom).
- The `heelonvault-core` crate follows semver: `cargo semver-checks` in CI
  rejects an API break without a major version.

## Tests

Integration tests live in `crates/heelonvault-core/tests/` and run against a
real SQLite database. They cover cryptography, authentication and brute force,
access control, SQL injection, absence of secrets in logs, GDPR (erasure,
portability), backups and account-key migration (`account_rekey_integration`).
To run them, see [DEVELOPMENT.md](internal/DEVELOPMENT.md).
