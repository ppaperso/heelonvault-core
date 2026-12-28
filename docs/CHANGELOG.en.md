# Changelog — HeelonVault

Language: EN | [FR](CHANGELOG.md)

All notable changes are documented here, in descending version order.
Format inspired by [Keep a Changelog](https://keepachangelog.com/).

---

## Unreleased

## [4.0.0] — 2026-12-28

> The private `heelonvault-premium` repository is removed: this repository now
> contains only the community code. The Premium features (user management,
> teams and shared vaults, certified audit reports, trust console,
> Pro Santé Connect sign-in, edition badge) are no longer compiled or
> displayed.

### Breaking changes (`heelonvault-core` API)

- Major version 4.0.0 for the whole product: the license-related types and
  traits are removed from the public API — `models::License`,
  `models::LicenseTier`, `models::SignedLicense`,
  `services::license_provider::{LicenseProvider, CommunityLicenseProvider}`,
  `services::audit_report_provider` (including `AuditReportProvider`,
  `CommunityAuditReportProvider`, `ReportError`, `GeneratedAuditReport`),
  the `AppError::LicenseExpired` variant and the `LicenseCheck*` audit
  actions.
- The community stubs that only returned `AppError::FeatureNotAvailable` are
  removed: `services::team_service` (`TeamService`, `CommunityTeamService`,
  `KeyShare`, `KeyRotationResult`), `services::federated_auth_service`
  (`FederatedAuthService`, `CommunityFederatedAuthService`,
  `AuthorizationStart`, `FederatedAuthSession`), and in
  `services::admin_service` the `AdminService` trait,
  `CommunityAdminService` and `CreateUserResult`. The
  `AppError::FeatureNotAvailable` variant is removed. First-admin bootstrap
  (`bootstrap_first_admin_with_recovery`, `BootstrapResult`) is unchanged.
- The team layer is removed: `models::{Team, TeamMember, TeamMemberRole}`,
  `repositories::team_repository`, the team repository type parameter of
  `VaultServiceImpl` (its `new` takes one argument less),
  `VaultAccessKind::TeamShare`, `Resource::Team`,
  `Action::{TeamManageMembers, TeamReadMembers}`, the `has_team_share` field
  of `Resource::Vault`, `AccessDeniedReason::{TeamLeaderRequired,
  TeamMembershipRequired}`, the `Team*` and `VaultSharedWithTeam` audit
  actions, `VaultRepository::{replace_all_key_shares,
  delete_key_shares_for_user_via_team}`, `VaultKeyShareEnvelope`, and the
  `granted_via_team` parameter of `VaultRepository::insert_key_share`.
- **Breaking API change**: the public `repositories::ip_rate_limit_repository`
  and `services::ip_rate_limit_service` modules, and `services::ServiceError`
  (which only held `Placeholder`), are removed. Per-account locking is kept.
  Migration 0016 and the `login_attempts_ip` table remain unchanged, but are no
  longer used by the application.
- Further removals tied to these deletions: the
  `AuditService::{log_license_check_success, log_license_check_failure}`
  methods and the `FederatedUserProfile` struct are removed; the
  `repositories::ip_rate_limit_repository` and
  `services::ip_rate_limit_service` modules take their traits
  (`IpRateLimitRepository`, `LocalIpRateLimitRepository`,
  `CombinedRateLimitService`, `LocalCombinedRateLimitService`), their
  implementations (`SimpleIpRateLimitServiceImpl`,
  `CombinedRateLimitServiceImpl`) and their types (`IpRateLimitPolicy`,
  `CombinedRateLimitPolicy`, `IpRateLimitStatus`, `IpLoginAttempt`,
  `SqlxIpRateLimitRepository`) with them. Removing variants renumbers the
  discriminants (no value contract, enums without `repr`) of
  `AccessDeniedReason::VaultAccessDenied` and `Action::BackupRestore`.
- Encryption always names the record it is for: `CryptoService::{encrypt,
  decrypt}` become `encrypt_with_aad` and `decrypt_with_aad`, which take a
  `services::aad::AadContext`; `decrypt_unbound` only reads older values. The
  functions of `account_key`, `auth_service`, `ssh_passphrase` and `totp_entry`
  take the account or the secret (`SecretRef`) the value belongs to,
  `SecretService` gains `create_secret_with_id`, and
  `MasterKeyRotationRepository` the reads and writes used by the migration.

### Changes

- The GTK application no longer offers the users/teams pages, the
  administration section, the certification menu, the license badge in the
  header and on the login screen, or the Pro Santé Connect button.
- The `premium`/`licensing` features and the `heelonvault-premium` dependency
  are removed from the workspace.
- Your vaults, entries and `.hvb` / `.hvba` backups are kept. The first
  sign-in re-encrypts the stored values (see "Security and dependencies"
  below); **an earlier version can no longer open the database afterwards**. A
  vault that another account shared with you
  through a team no longer appears and can no longer be opened; vaults you
  own are not affected. Team data is not deleted from the database.
- The application no longer records audit events in the `audit_log` table.
  Existing entries remain in the database; diagnostic JSON logs are separate.
- The SSH key editor is more compact and easier to read: the passphrase fits
  on one line right under the private key, only shows when it can apply
  (hidden for an unencrypted key) and becomes required (`*`) for an
  encrypted key. The encrypted / not encrypted badge follows a pasted key as
  well as an imported one, and a passphrase refused at save time is reported
  under its field, which gets the focus. Other form errors show above the
  save button. The import button is lighter and the key uses a monospace
  font.
- The SSH key editor can import an existing key file (**Import from file…**):
  a private key fills the private key field, a public key (`.pub`) fills the
  public key field, and an encrypted private key invites filling the
  passphrase. Importing a private key also picks up the `.pub` file sitting
  next to it (same name with `.pub` appended) to fill the public key field; a
  warning message invites importing or pasting the public key when no usable
  sibling exists. Files are detected from their content (1 MB maximum, UTF-8);
  unrecognized files are refused with a translated message. The source file
  is never modified and its content never reaches the logs.
- The SSH key editor can also generate an ed25519 key pair (**Generate…**)
  instead of importing a file: a dialog asks for an optional passphrase (the
  exported private key is then encrypted with it) and an optional comment for
  the public key line, then fills the fields like an import. Generation runs
  off the UI thread and the produced key is re-verified with its passphrase
  before being shown.
- `heelonvault-core` adds `services::ssh_key_file` (content detection and
  size-capped reading of SSH key files).
- `heelonvault-core` adds `services::ssh_key_generate` (ed25519 pair
  generation, OpenSSH export encrypted with an optional passphrase,
  re-verified before being returned).
- The SSH key sheet offers **Export…** while editing: a dialog pre-fills the
  folder (`~/.ssh` by default) and the file name (derived from the title,
  editable), then writes the pair without ever overwriting an existing file —
  private key as `0o600`, `.pub` public line as `0o644`, symbolic links
  refused, and a translated message on collision. The private key is
  decrypted only at export time, off the interface thread.
- `heelonvault-core` adds `services::ssh_key_export` (`~/.ssh` destination
  created as `0o700`, exclusive creation with permissions from the start,
  collision and symbolic-link refusal, sanitized file name).
- Saving an SSH key now verifies an entered passphrase against the key: a
  wrong passphrase on an encrypted OpenSSH key blocks the save with a
  translated message, and a passphrase entered for an unencrypted key is
  refused. An encrypted key cannot be saved without its passphrase (creation,
  key change, or explicit removal in edit mode), and the editor shows an
  encrypted / not encrypted badge after an import. In edit mode the entered
  passphrase is checked against the stored key. PEM/PKCS#8 passphrases cannot
  be verified (save allowed). `heelonvault-core` adds
  `services::ssh_key_verify` and the `AppError::SshKeyRejected` variant.
- When editing, a secret's type can no longer be changed: only the button of
  the current type stays visible and the row is disabled (the type is immutable
  in the database). Creation still offers all four types.
- Creating or editing a secret that is not a password (API token, SSH key,
  secure document) no longer shows the Username and URL fields, which only
  make sense for passwords. The "Incomplete" badge on a card no longer flags a
  missing login or URL for these types: it only applies to passwords, or to
  any entry with no stored value.
- Password editing now distinguishes a generated preview from the value ready
  to save. Previous passwords are encrypted and the latest ten cannot be
  reused for the same entry. A database migration is applied on first launch;
  history starts with the first replacement after upgrading.
- Custom `SecretRepository` implementations must implement the new history,
  rotation and password-move methods to support password updates and moves.
- Secure documents are chosen with **Browse…** and their content is encrypted
  in the vault (10 MB maximum), instead of storing only their path.
  Executables, scripts, macro-enabled Office files, shortcuts and disk images
  are refused, even when renamed. **Export…** restores a copy of the document;
  the export is recorded in the audit log. Older entries keep their path until
  the file is chosen again.
- `heelonvault-core` adds `services::document_policy` and the
  `AppError::DocumentRejected` variant; `SecretService` refuses an executable
  document or a forbidden file type.
- The "Show the current secret in the editor" option (Profile & Security)
  now also pre-fills API tokens and SSH private keys when the editor opens,
  not just passwords. Saving without editing the value keeps the stored
  ciphertext. Secure documents stay behind the **Export…** flow.
- A password entry can store the site's TOTP (two-factor authentication) code
  (#159): paste the `otpauth://totp/…` link or the secret key the site shows
  into the editor. The editor shows the live code. On the card (grid and
  list), an animated ring counts down the code's validity with the seconds
  left; the code is masked, a click shows it until it expires, a second click
  copies it. From 9 seconds left, ring and code turn red and the code pulses.
  The clock button copies the current code, computed on demand like a
  password copy (the clipboard is cleared after its usual delay, independent
  of the code's validity). The key is encrypted with the vault key and
  follows the entry when it moves. The `type:totp` search lists these entries.
- Administrator sign-in: the "Admin" badge is no longer appended twice to the
  header (`Gtk-CRITICAL gtk_box_append` warning when the main window opens).
  It now sits after the PIN badge and its tooltip follows a language change
  without restarting.

### Security and dependencies

- Every encrypted value of the database is now bound to its place (table,
  column, record, and owning vault or account) through the associated data of
  AES-256-GCM. A value copied to another row, another column or another sealed
  metadata field no longer decrypts, and neither does a value taken from a
  backup file. Existing values are converted at the first sign-in, without
  changing any key or password; an older value put back afterwards is refused.
  The formats of `.hvb` and `.hvba` files do not change.
- In a multi-account database, an account still at the oldest format keeps its
  master-key envelope: its values are bound and re-checked at every sign-in. A
  recovery envelope at format v1 is only converted when the phrase is typed
  again. Reinjecting an older version 2 password envelope reopens the
  migration and makes unbound values readable again: a known limit of the
  local threat model, detailed in the architecture.
- Migrating an account of the oldest format no longer loses the keys of vaults
  in the trash: their secrets can still be restored.
- `serde_json` 1.0.154 → 1.0.157 fixes RUSTSEC-2026-0649 (`RawValue`
  deserialized from a map skipped JSON validation), RUSTSEC-2026-0650 (stack
  overflow when parsing untrusted input) and RUSTSEC-2026-0659 (non-UTF-8 error
  message for a `bool` map key). `serde`, `serde_core` and `serde_derive`
  1.0.229, yanked, move to 1.0.230. No other dependency changes; SBOM
  regenerated (#138).
- The `tls-rustls-ring-webpki` feature of `sqlx` is removed from the
  `heelonvault-core` dependencies: the vault is 100% local SQLite and this
  feature only pulled rustls, ring and webpki-roots into the dependency
  graph. Downstream crates that relied on this transitive feature
  unification must now declare it themselves.
- Workspace metadata (`edition`, `rust-version`, `authors`, `license`,
  `repository`) and shared dependency versions are factored into the root
  `Cargo.toml` (`[workspace.package]` and `[workspace.dependencies]`); member
  crates inherit via `workspace = true`. No code change, no version bump.
- The pinned development and release toolchain moves from Rust 1.100.0 to
  1.101.0, while the MSRV remains 1.98. Sixteen locked dependencies are
  updated, including `flate2` 1.2.0, `tokio` 1.55.1 and `uuid` 1.30.0;
  `sirocco` 0.4.3 and `adler32furious` 0.1.2 enter the lockfile and the SBOM
  as an optional `flate2` backend that HeelonVault does not enable, so they are
  not compiled into the application. `target-lexicon` stays at 0.13.5 because
  `cfg-expr` requires that exact version. The SBOM is regenerated.
- The local Windows MSI build now uses `--locked`: it fails instead of silently
  resolving dependencies that differ from the audited `Cargo.lock`.
- Login TOTP no longer tries a hard-coded legacy development key. Secrets
  sealed with that public key are rejected instead of being migrated
  automatically; affected early development databases can first sign in with
  3.0.0 to attempt migration, or use the recovery flow and re-enroll TOTP.
  Decryption failures are logged, and TOTP setup payloads redact secrets in
  `Debug` output.
- Opening a card URL is limited to HTTP(S) URLs with a host and no embedded
  credentials. Rejected links have no clipboard, usage-count or audit side
  effects; the message now identifies a missing `https://` scheme in particular.
  Login, restore, CSV import, vault operation and PIN setup dialogs no longer
  display raw internal error strings; failures are logged.
- `field-offset` moves from yanked 0.3.7 to 0.3.8; the SBOM is regenerated.
  Login password buffers and the strength widget avoid unnecessary plaintext
  copies. Dead display fields and stale lint suppressions were removed, and
  the agent skill copies are now checked for drift.
- An SSH key's passphrase is no longer stored in clear in the database (#154):
  it is encrypted with the vault key, like the private key. Existing
  passphrases are encrypted on the first unlock, before the automatic backup;
  earlier backups still contain them in clear (see the update guide). In the
  editor the field is masked (eye icon) and only pre-filled when "Show the
  current secret in the editor" is on; left empty without pre-fill, it keeps
  the stored value.
- `heelonvault-core` adds `services::ssh_passphrase` and the
  `SecretRepository::{move_secret_with_metadata, replace_metadata}` methods
  (default "not supported", to implement in custom repositories).
  `SecretService::create_secret` / `update_secret` refuse metadata holding a
  clear `ssh_passphrase` (`AppError::Validation`).
- `heelonvault-core` adds `services::totp_entry` (parses an `otpauth://` URI
  or a base32 key, seals it under the vault key, computes codes, `TotpDisplay`
  display parameters); the period and digit count are also kept in clear
  (`totp_period`, `totp_digits`, not secret) to draw the countdown without
  opening the key.
  `PasswordMove` gains `previous_metadata_json` and `metadata_json`: moving a
  password rewrites its metadata in the same write and refuses it if they
  changed in the meantime. The `totp-rs` `zeroize` feature is enabled (no new
  dependency).
- Audit event details (vault and secret creation, view, field copy, update)
  are built with `serde_json` (#161): a title or vault name holding quotes, a
  backslash or a control character no longer produces invalid JSON.
- `qrcode` moves from 0.14 to 0.15 (TOTP enrolment QR code, unchanged API,
  still on `image` 0.25) and the unused `rstest` test dependency is removed
  with its transitive crates (#151). SBOM regenerated.
- Routine dependency refresh: 119 semver-compatible updates, including
  `tokio` 1.55, `rustls` 0.23.49 and `libsqlite3-sys` 0.40 (bundled SQLite
  stays 3.54.1). `cargo audit` reports no advisory; SBOM regenerated.
- `heelonvault-url-check` switches its TLS provider from `ring` to
  `aws-lc-rs`: rustls 0.23.48 deprecates `ring::default_provider()` (no
  post-quantum key exchange). `aws-lc-rs` was already shipped via `reqwest`,
  so the binary gains no new dependency.
- `deny.toml` gains two documented `multiple-versions` skips (`windows-link`,
  `windows-sys`): tokio 1.55 and rustix 1.1.7 moved to the 0.101 series
  while parking_lot_core and errno remain on older series.

---

## [3.0.0] — 2026-12-03

> Updating from 2.1.1: **no database migration**; your vaults, settings and
> `.hvb` backups carry over unchanged. The breaking changes below only concern
> the `heelonvault-core` library API (developers); for users, 3.0 mainly brings
> a new look, described in [3.0 look](#30-look-105).

### Breaking changes (`heelonvault-core` API)

- Major version 3.0.0 for the whole product: `chrono` is removed from the public
  API. `IpRateLimitStatus::locked_until` and `IpLoginAttempt::timestamp`
  (`repositories::ip_rate_limit_repository`) are now `time::OffsetDateTime`. The
  redundant `unsafe impl Send/Sync` on `IpRateLimitStatus` (and their
  `#[allow(unsafe_code)]`) are removed: the type is `Send + Sync` automatically.
- New public trait `services::local_time_zone::LocalTimeZone` (implementations
  `UtcTimeZone` and `FixedOffsetTimeZone`): the library no longer reads the
  local time zone itself; the binary injects an implementation backed by the
  system tz database.

### Security and dependencies

- Replaced the yanked `pin-project-lite` release: 0.2.17 → 0.2.19 in both
  lockfiles. This transitive dependency (Tokio, Hyper, futures, gio) brings no
  code change; `cargo audit` rejects a yanked version. SBOM regenerated.
- RUSTSEC-2026-0620 remediation (`curve25519-dalek`, incorrect scalar
  multiplication in the AVX-512 backend): `curve25519-dalek` 5.0.0 → 5.1.0,
  pulled by `ed25519-dalek` for license signature checks. HeelonVault builds
  never enabled that backend (stable toolchain, no `avx512` cfg or
  `target-cpu=native`); the update closes the advisory.
- Pinned the development and release toolchain to Rust 1.100.0 in both
  repositories (#93), with no code change; the minimum supported Rust version
  remains 1.98 and CI still checks compilation under 1.98.0 separately. The
  unused `cargo-deny` entry of `[workspace.dependencies]` (the tool is installed
  by CI), reported by the new Cargo lint `unused_workspace_dependencies`, is
  removed; the lockfile is unchanged.
- RUSTSEC-2026-0592 remediation (stack overflow in `Url::origin()` on nested
  `blob:` URLs): `url` 2.5.8 → 2.5.9 (and `form_urlencoded` 1.2.2 → 1.2.3) in
  both lockfiles. SBOM regenerated.
- RUSTSEC-2026-0543 (`chrono` unmaintained) remediation, which had blocked the
  scheduled supply-chain run since 2026-11-12: `chrono` is removed from core,
  the application and premium in favour of `time`, already in the tree (no new
  dependency). Instants are still stored and compared in UTC with the same
  persisted formats (RFC 3339; `login_attempts_ip` keeps the `+00:00` suffix,
  now fixed-width so that lexicographic SQL comparison follows chronological
  order).
- Local time: the application goes through GLib (`ui::local_time`,
  `GlibLocalTimeZone`), which is thread-safe and applies the DST rules of each
  instant; explicit UTC fallback if the zone is unavailable. Log timestamps and
  daily rotation unchanged.
- `cargo-deny`: `[graph] targets` restricts the analysis to shipped targets
  (Linux x86_64, Windows x86_64 GNU, macOS aarch64 kept) and still fails if a
  vulnerable or unmaintained dependency enters a shipped target.
- `zxcvbn` 3.1.1 → 3.1.2 in both lockfiles: the new release no longer depends
  on `chrono`, even on `wasm32`. `chrono` is gone from the lockfiles entirely,
  together with `iana-time-zone` and `windows-*` crates only it pulled in;
  `fancy-regex` 0.18 → 0.20 and `itertools` 0.14 → 0.15 follow. The temporary
  `cargo-audit` exception for RUSTSEC-2026-0543 (`.cargo/audit.toml`) is
  removed: the released version carries no audit exception (#82). SBOM
  regenerated.
- RUSTSEC-2026-0486 remediation: `rustix` 1.1.5 → 1.1.6 in both lockfiles. SBOM
  regenerated.
- RUSTSEC-2026-0459 (SQLite) remediation: SQLx 0.9.1 from crates.io (minimum
  required in core, premium and the shim), which bundles SQLite 3.54.1 through
  `libsqlite3-sys` 0.39.1. The temporary Git pin of SQLx commit
  `10462fa4414c6c7f1ed1d39bb31678e3b726878c`, used while this version was in
  development, is removed from both repositories and `cargo-deny` no longer
  allows any Git source (#75). SBOM regenerated.
- New compatibility test
  `crates/heelonvault-core/tests/release_2_1_1_compatibility.rs`: bundled SQLite
  version ≥ 3.54.0, historical schema pinned by SHA-256 digest, fixed synthetic
  ciphertext vectors decrypted for all four secret types, backup/restore into a
  separate database. Vectors are never regenerated to accommodate a format
  change.

### Platforms and graphical qualification

- Delivery scope: Linux first, then Windows 11. macOS development and
  distribution are paused: `macos-dmg-rc.yml` no longer has a tag trigger and
  its job is disabled (`if: ${{ false }}`), including manual runs; older DMGs
  are not recommended for production. README, QUICKSTART, UPDATE_GUIDE and
  USER_GUIDE (FR and EN) updated.
- Linux graphical certification: Wayland only with `G_DEBUG=fatal-warnings`,
  through the new `scripts/run-wayland-tests.sh` (headless labwc compositor,
  1920×1600 output, input seat). Xvfb/X11 removed from CI and from the
  guide-screenshot workflow; X11 is not certified (#76). Detailed audit:
  `docs/internal/GTK_BACKEND_QUALIFICATION.md`.

### Passwords and passphrases (#88)

- Secret editor: **Password / Passphrase** selector above the field, saved with
  the entry, and a **Generate** button opening a generator panel: monospace
  preview (digits and symbols colored), entropy in bits with the ANSSI level,
  **Regenerate** and **Use**. Password: length, character classes, look-alike
  exclusion; passphrase: number of words, language, separator, capitalization,
  extra digits and symbols. Minimums follow the 80-bit floor (and at least 15
  characters, the length from which the editor accepts saving a new password).
  Replacing a different value asks for confirmation. The last settings used are
  remembered per installation (never the value); the recipe of a generated value
  is saved with the entry and reused when editing, then dropped as soon as the
  value is edited by hand. The preview is wiped when the panel closes, after use
  and on lock; generator settings do not trigger the "unsaved changes" warning.
- Strength indicator: no "add categories" hint from 20 characters on; in
  passphrase mode, the word count replaces the character-class badges.
- Dashboard, sidebar and search: passphrases have their own icon, accent border
  and a clickable **Passphrase** badge; the **Types** section gains a
  **Passphrases** entry (**Passwords** now lists classic passwords only);
  `type:passphrase` lists them. The trash shows the right type too.
- Strength of stored passwords (dashboard, Security Center, editor): from 20
  characters on, character classes are no longer required (NIST SP 800-63B-4,
  ANSSI), so a long lowercase passphrase is no longer reported weak by default.
  In return, such a password with fewer than three classes must get the
  estimator's top score: a few common words glued together
  (`onlylowercaseletters`) stay weak. Verdicts below 20 characters are
  unchanged.
- New configurable generator in `heelonvault-core`
  (`services::password_generator`, `PasswordService::generate_from_recipe`,
  default method): passwords (length, classes, ambiguous-character exclusion)
  and passphrases (English and French BIP39 lists without accented words,
  separator, capitalization, extra digits and symbols). The policy is expressed
  in entropy: any recipe below 80 bits (CNIL floor) is refused and the defaults
  exceed 100 bits (ANSSI "strong" level). Unbiased sampling from the OS random
  generator; a recipe holds no secret. Only the `french` feature of the already
  used `bip39` crate is enabled (no new dependency).
- New `models::PasswordKind` type (`password` / `passphrase`), read from the
  item metadata (`password_kind`, missing = password): no migration, existing
  items and 2.1.1 backups are unchanged.
- Security Center: a "Passwords: N · passphrases: M" breakdown is shown under
  the analysis coverage, an **All types / Passwords / Passphrases** filter
  complements the vault filter, passphrases carry a dedicated badge and their
  findings (weak, reused) are worded for a passphrase. In `heelonvault-core`,
  `SecurityEntry::password_kind` and `SecurityReport::password_kind_count`
  (compatible additions).

### Automatic backups (#100)

- New `services::auto_backup` module in `heelonvault-core` (compatible
  additions), the basis of automatic backups. An automatic backup (`.hvba`) is
  encrypted (AES-256-GCM) with a random data key, itself encrypted with the
  account key unlocked during the session; the authenticated header carries the
  account-key envelopes already stored in the database (master password and
  recovery phrase), so a backup opens with either one and nothing new is stored.
  An account still in the historical format (no account key) is refused, as its
  envelope holds the key itself. The manual `.hvb` export remains the portable
  format.
- Each backup is written, read back and verified in the local folder, then
  copied to the mirror folders (e.g. a NAS share), each copy being read back and
  compared by SHA-256. A missing mirror (share not mounted) is reported and
  never created, so an empty mount point cannot fill the local disk. Retention
  per destination: 7 daily, 4 weekly, 6 monthly; only `heelonvault-<date>.hvba`
  files are affected.
- Health check before each backup (`PRAGMA quick_check`, `foreign_key_check`,
  schema version, database and WAL sizes, entry, vault and account counts): a
  database that fails is not backed up and nothing is deleted, so a damaged
  database cannot push good backups out. On-demand restore test: the latest
  backup is decrypted into a temporary copy, checked read-only and deleted,
  without touching the live database.
- Triggers: at unlock when the last successful backup is older than 24 h, at
  close when the content changed (fingerprint of entries, copy counters
  included, vaults, accounts and shares; merely logging in is not a change),
  manually, and after a master-password change. History in `backup-journal.json`
  (dates, file names, digests, sizes, counters: no secret). The `VACUUM INTO`
  snapshot is now shared with the manual export. No new dependency.
- Application: automatic backups are on by default, in the `backups/` folder
  next to the database (e.g. `~/.local/share/heelonvault/backups/`). A backup
  runs in the background at unlock when the last one is older than 24 h, and at
  logout, window close or lock (auto-lock included) when the content changed;
  another one follows each master-password change. A discreet message confirms
  the backup or reports a failure; a failure at close is reported at the next
  unlock. One backup at a time; quitting waits at most 30 s for a running
  backup. Administrators only, like the export.
- Sign-in screen: **Restore my database** also accepts `.hvba` automatic
  backups, with the same recovery phrase and the same flow (new password,
  restored database, then restart).
- New **Backups** page (sidebar, Account section, administrators):
  - **Status**: a banner shows the overall state (up to date, never backed up,
    older than 7 days, missed mirror copy, failed, off) with the date of the
    last verified backup and a **Back up now** button. A pill on the sidebar
    entry flags a failure, a missed mirror copy or an overdue backup.
  - **Destinations**: local folder (**Open** button) and mirror folders, such as
    a folder on a NAS. They are added through a folder chooser and removed in
    one click; their state (available, missing because the share is not mounted,
    unreachable) is checked in the background.
  - **Schedule and retention**: two switches (daily at unlock, on close when
    changed) and the retention policy.
  - **Database health**: integrity, references, content, size, schema version,
    and a restore **Test** button.
  - **History**: the last 10 backups, with date, trigger, outcome, size and
    mirror copies.

### 3.0 look (#105)

- Redesigned sign-in screen, sober and professional: flat light-grey title bar
  (language menu with a globe on the left, product name, discreet close cross),
  then a dark brand banner (logo, "HeelonVault · Secure vault", the "Your
  secrets stay with you." promise and a reminder of the key model). Below, on
  white, the **Unlock your vault** title and subtitle are left-aligned. Username
  and password are grouped in a grey libadwaita boxed list (`EntryRow`,
  `PasswordEntryRow`) with sentence-case titles instead of uppercase labels; the
  "username, display name or email address" hint becomes a tooltip. Full-width
  **Unlock vault** button with a padlock, then **Restore my database** on the
  left and **Quit** on the right as quiet links; restoring is offered only while
  entering credentials. Footer under a hairline: licence ("Certified by
  Heelonys" pill in the Professional edition, licensee name in the tooltip) and
  version. On first launch the window opens at 440 × 650 instead of a size
  proportional to the screen; a previously saved size is still used. The flags
  are replaced by a **Français / English** menu; live retranslation is
  unchanged.
- The two-step verification step, the first-run wizard and the database restore
  window follow the same model: fields in boxed lists, master-password strength
  advice under the list, recovery phrase on a neutral background, warning as a
  borderless amber banner. The two-step verification icon, missing on some
  systems, is replaced by a bundled icon.
- Main window: flat white title bar (title, version as a plain caption, licence
  as a light pill), dialogs included. Light grey sidebar without boxed groups:
  libadwaita navigation lists, discreet section titles, teal-tinted selected
  row. Zero counters are hidden (weak passwords, duplicates, empty vault, and in
  the status row: non-compliant, incomplete, never used) instead of showing red
  "0" pills; the total stays visible. Status row, sort and view switches sit on
  the canvas without a frame, as neutral segmented controls; neutral search
  field border; neutral filter and status chips, amber kept for partial loads.
  Dead CSS rules in the affected stylesheets are removed.
- Secret cards: white cards with a neutral hairline and a single soft shadow,
  without the coloured left stripe; the secret type reads from its icon tint.
  Title in body text, readable login and domain (contrast of at least 4.5:1,
  reduced opacities removed). In the grid, login and domain keep their line even
  when empty, so chips, badges and actions sit at the same height on every card.
  Sentence-case badges ("Strong", "Weak"…), neutral copy counter and origin
  vault, a "Shared" badge distinct from the counter; the keyboard-selected card
  gets a teal ring instead of blue. The list view follows the same rules. Dead
  CSS rules of the card stylesheet removed.
- Secret editor: header on the canvas (**Back** button, title, subtitle), a
  single white card whose two columns are split by a hairline, without nested
  frames or teal borders. Sentence-case field labels; fields, notes, category
  and tags use the neutral entry style; selected choices (type, vault, password
  or passphrase) in solid teal; generator panel and edit notice on a neutral
  background. Profile & Security: white identity card with a neutral hairline
  instead of the gradient, flat pills, grey read-only row. Short labels moved to
  sentence case in both languages (two-factor "Enabled" without emoji,
  "Current"/"Target" vaults, share roles).
- Other screens: Security center (neutral banner, flat amber or green depending
  on the state instead of a gradient, white metric cards, teal selection),
  Backups page (status card tinted by state instead of a coloured stripe,
  sidebar entry aligned with the others), update banner (white card without
  stripe or gradient), trust console (white surfaces, semantic badge colours
  instead of hardcoded blues, sentence-case "Free", "Active", "Missing"),
  popovers and tooltips (unified radius, system font). The panic-mode
  stylesheet, entirely unused, is removed together with other dead rules (card
  menus, navigation drawer, key-change progress).
- A single **Back** button, identical everywhere (flat, teal arrow and label):
  Profile & Security, Users, Teams, the secret editor and the two-step
  verification step, which so far showed three different renderings (arrow in
  the text, a framed button whose arrow vanished on a language change). The
  Security center and Backups page, which had none, get one to return to the
  secret list. Page headers follow the same model (Back, then a left-aligned
  title).
- **Users** and **Teams** pages (Professional edition): the role shows as a
  sentence-case pill ("Admin" and "Leader" in light teal, "User" and "Member"
  neutral, instead of lowercase "admin", "user"…), and each row's **Delete** and
  **Remove** actions become flat red-text buttons instead of a solid red button
  repeated on every row. Last inherited rules aligned with the guidelines:
  generator check buttons without a gradient, inline status messages in semantic
  colours (a success is no longer teal), dead generic card rules removed.
- New native scenario `native_login_scenario` (Wayland, `fatal-warnings`):
  contrast of at least 4.5:1 on sign-in, the TOTP step and the wizard, minimum
  width honoured, retranslation from the language menu, captures available
  through `HEELONVAULT_UI_SNAPSHOT_DIR`.

- Header license badge redesigned as a flat hairline pill (24 px, no shadow,
  sentence case): **Free** on a neutral grey background with a grey dot,
  **Premium** on a very light teal background with a checked shield. It
  replaces the dark "HEELONYS CERTIFIED | CUSTOMER" seal. A tooltip gives the
  edition, its state (active or expired), the holder, a masked reference
  (`HV-…-8F4A`) and the validity date; clicking the Premium pill opens the
  license diagnostics.

### Interface fixes

- Links to the Professional offer: **Learn more** (profile, Free edition), the
  upgrade prompts in the Users and Teams windows, and **Upgrade to Pro** in the
  license diagnostics now open the HeelonVault website,
  <https://heelonvault.heelonys.fr>. The former page on the Heelonys site no
  longer exists, and the diagnostics opened that site's home page. On Windows
  these links did not open the browser at all; they now use the same mechanism
  as the help button and secret websites.
- Editor: the **Document** type hint promised file import and encryption "in a
  follow-up step"; it now states that only the file path is saved, without
  importing or encrypting the document. Fixed a missing accent in the French
  editor subtitle.
- Search: the full-width search bar, above both the sidebar and the secrets,
  gives way to a compact bar at the top of the secrets panel, next to the
  results it filters; the sidebar now spans the full window height. The
  **MultiVault** button becomes a **This vault | All vaults** scope switch next
  to the field, and the field's placeholder states the scope ("Search this
  vault" or "Search all vaults"). When nothing matches in the vault, **Search
  all vaults** widens the search in one click. `Esc` clears the search and
  hands the keyboard back to the list; `Ctrl+F` returns to the list from
  another page (Profile, Trash…) before focusing the search.
- Creating a secret: the small **+** icon in the header bar, away from the
  secrets, gives way to a clearly visible **New secret** button at the top right
  of the secrets panel, next to the search. An empty vault offers **Create a
  secret** directly, and the `Ctrl+N` shortcut opens the editor from any page
  (unsaved changes are protected as for any navigation). On a shared vault where
  you are not an administrator, the button is greyed out and its tooltip
  explains why, instead of a refusal after the click. The title of a vault that
  became inaccessible no longer reverts to "No secrets yet" after a language
  change.
- Trash: no longer a header bar icon opening a separate window, but a
  **Trash** sidebar entry, under the categories, that opens in the main panel
  like Backups, Profile, Users or Teams (shared **Back** button). A counter
  shows how many secrets are waiting. Each row shows the secret's icon and
  type, login, the vault it returns to and the deletion date in local time
  (instead of raw UTC). **Restore** and **Delete permanently** confirm with a
  notification; permanent deletion and **Empty trash** ask for a confirmation
  whose default button is **Cancel**. After deleting a secret, the notification
  offers **Show trash**. Every action re-checks access to the vault.
- Notifications: the text of every notification was unreadable (ink on ink)
  and an action button such as **Show trash** was white on white: generic theme
  rules (headings, text buttons) overrode the notification ones. Every
  notification now follows the same style (ink background, white text,
  translucent white pill button), including on hover, press and when disabled.
  Their text is shown as is: a name containing `&` or `<` (such as "R&D") used
  to produce an empty notification.
- Trash: **Empty trash** only emptied the first vault while the list showed
  deleted secrets from all your vaults; secrets from the other vaults stayed
  despite the confirmation. Every listed vault is now emptied.

- Dashboard: the **list** view becomes the default (an already saved choice,
  grid or list, is kept). The copy count of each secret, hidden so far in list
  view, is shown there as the first badge, aligned across rows; the badge (copy
  icon and number instead of "↗") shows "Copied N times" as a tooltip and
  updates on each copy. The default sort, which already ranked secrets from most
  to least copied, is presented as such: the misleading "Sort by recency" button
  becomes "Sort by copy count" with a copy icon. The order stays stable while
  copying and refreshes on reload.
- Dashboard, grid view: redesigned cards. The title, the information users scan
  for, wraps on two lines instead of being cut after a few letters (full title
  as tooltip), next to the type icon. The copy counter moves to the top-right
  corner of the header, always visible: it was the last badge of a row that
  never wrapped and got drowned or clipped. At most two status badges are shown,
  the most at-risk first (weak, duplicate, incomplete, then strong, shared,
  health access); the others are folded into "+N" with their names as tooltip,
  so a busy card no longer widens the whole grid. Every card of a grid has the
  same size, actions are aligned at the bottom right, and the origin vault of a
  cross-vault search is an info line with a vault icon (the emoji, shown as a
  box on some systems, is gone; plain label in list view).
- Dashboard: the two text lines above the secrets ("Vault loaded…" and "4/4
  loaded entries shown · All types · Audit: All · No search") are replaced by
  chips, shown only when they carry information. A status chip appears only
  while loading, for partial ("Partial · 1/2 vaults", amber, with the Retry
  button) or unavailable results, and in MultiVault mode; the full explanatory
  sentence stays available as a tooltip. When a filter is active, a
  "shown/loaded" counter and one chip per filter (type, audit, search) appear;
  clicking a chip removes that filter, "Clear all" removes them all. Without
  filters or anomalies, no line is shown.
- Dashboard: category and tags appear as badges on the cards (category and three
  tags in the grid, category and a "+N" counter in the list to keep columns
  aligned; hidden tags are listed in the tooltip). Clicking a badge fills the
  search with the matching query (`category:…`, `tag:…`); double-clicking a
  badge does not open the editor.
- Secret editor, category and tags: the two free-text rows become a single row
  of badges. One category and up to 5 tags (strict limit, "2/5" counter); Enter,
  Tab or a comma turns the input into a badge, the cross or Backspace removes
  it. Categories and tags already used in the displayed vaults are suggested
  while typing (most used first); input that differs only by case or accents
  reuses the existing spelling, without duplicates. A "?" button explains their
  use. Storage format unchanged (no migration); a secret that already has more
  than 5 tags keeps them all.
- Sidebar: the "Categories" section, which filters secret types, is now called
  "Types" ("All types"), so it is no longer confused with the Category field.
- Secret editor, URL check: the four permanent lines of text under the URL field
  are replaced by a single compact row, hidden without a URL. A coloured badge
  with an icon summarises the local assessment (HTTPS, unencrypted HTTP,
  internal host, invalid URL…); a second badge only appears for the online check
  (progress indicator, then "Valid TLS", "TLS failure" or "Unknown state"). The
  "Check" button is only shown when a check is possible; detailed explanations
  move to tooltips and an ⓘ popover. A result stays displayed when returning to
  the secret as long as the checked host (scheme, domain, port) is unchanged;
  another host starts from a clean bar. Results are kept in memory for the
  session only (never saved) and are wiped on lock and logout. Per-check
  consent, cancellation of a running check on edit and message substance
  unchanged; live retranslation added.
- Login history: the date follows the interface language (keys
  `login-history-date-*` and `month-*`, previously unused) instead of hard-coded
  French month names, and the time is converted to the local zone with the
  offset in force at that date.
- CSV import reject report: timestamp in explicit UTC (`Z`) in the file name and
  header, since the library cannot read the local zone soundly.
- Secret lists: obsolete load successes and failures are rejected after a newer
  request or security lock. Reloading clears old rows, actions and counters.
  MultiVault now distinguishes complete, partial, unavailable and empty results,
  counts inaccessible vaults and unreadable entries, and offers a retry. A live
  summary shows visible/loaded entries and active category, audit and search
  filters; audit counts cover loaded entries only.
- Secret editor: unsaved-change indicator and keep/discard confirmation before
  Back, Cancel, sidebar navigation, another editor or window closure. Ctrl+S
  uses the existing save validation and pending guard. Initial loading cannot
  overwrite user input; security locking discards the draft and invalidates late
  UI completions. No draft is saved to disk.
- Secret editor: while saving or deleting, the form and buttons stay disabled
  until the result arrives (RAII guard in the new `operation.rs` module);
  opening another editor during the operation is explicitly refused. On failure,
  the form is re-enabled to correct or retry.
- PIN badge: the header PIN button and the Profile & Security section (including
  the protection-summary checkmark) now update together, including on cache
  expiry, through a single `refresh_pin_state` channel.
- Window-close busy message generalized ("a data operation is in progress"), new
  translated string `add-edit-operation-in-progress` (FR/EN).

---

## [2.1.1] — 2026-10-25

### User documentation

- Task-based user guides rewritten in French and English, clarifying recovery,
  backups and edition boundaries.
- Bilingual screenshots regenerated from production widgets with synthetic data;
  obsolete images removed. Isolated generation, image provenance and hashes,
  lightweight CI validation and pre-release freshness checks.

### Interface polish

- Password editor: the "password field is empty by default" hint appears only
  while editing with current-password prefilling disabled in the profile; it is
  absent when that option is enabled and when creating a secret.

- Deep-teal primary actions, rounded corners and subtle elevation; light
  bordered secondary actions, softly tinted utility controls on hover and red
  destructive actions. Sign-in, PIN unlock and release notifications share the
  same visual language; pills remain for selectors.
- Popovers use a single bordered, elevated panel without repeated frames around
  nested layout boxes. Spaced menu rows, subtle separators, visible keyboard
  focus and destructive colors preserved on hover.
- Secret cards no longer move on hover, and border widths stay constant,
  including on selection: titles and actions no longer shift. More legible copy
  controls.
- Lighter view/sort selectors: a quiet shared surface and a light active option
  with a teal underline, distinct from hover. GTK components, bundled icons and
  logical dimensions retained for Linux, Windows and macOS.
- Native GTK tests cover rest/hover/press/focus/disabled states, stable geometry
  and compact windows, with optional captures for visual and HiDPI validation.
- Fixed contextual-control contrast: dark connected-identity text on a light
  header button, white editor back text on teal and white delete text on red.
  Label and icon contrast checked across interactive states.

### Search and keyboard

- Arrow keys and editing shortcuts are no longer intercepted by the secret list
  while focus is in search or another field (editor, notes, profile, password,
  numeric setting). A previously selected card can no longer redirect `Ctrl+C`
  to copying a secret.
- `Ctrl+F` (`Cmd+F` on macOS) selects the existing search text. `Enter`
  immediately applies the current text and focuses the first visible result;
  without results, focus stays in search. Card navigation is limited to visible
  results, with translated keyboard guidance and native GTK regression tests.

### Security center

- Automatic background analysis at sign-in and after PIN unlock, then after
  secret, trash, import, vault and team-access changes made in the application.
  The badge no longer requires opening the center.
- Explicit states: updating, affected-item count, zero only after a complete
  analysis without findings, unavailable report or error/incomplete coverage.
  Translated tooltips; a missing report is never presented as healthy.
- Closely spaced requests are coalesced; viewing the latest report avoids
  redundant analysis. Leaving the page no longer cancels the calculation;
  locking/signing out cancels queued or running analyses and prevents late
  results.
- Native GTK tests with real SQLite cover off-page analysis,
  creation/deletion/restoration, coalescing, navigation, incomplete reports,
  errors and locking.

### Update notifications

- Optional background discovery of stable releases from the official GitHub
  repository at startup, at most once every 24 hours. No request before consent,
  which is stored per operating-system user; manual checking remains available
  with automatic checks disabled.
- Nonblocking HeelonVault-branded banner for initial consent, release
  notes/downloads and deferral. Dedicated Profile & Security panel with
  installed version, progress and explicit offline/configuration-error states,
  in French and English.
- No automatic download or installation and no vault, account or license data
  sent. Bounded network time and response size, redirects rejected and links
  restricted to the official repository. Release discovery does not attest
  package authenticity or security.
- Tests cover semver comparison, consent, persistence, HTTP errors, size limits,
  network deadlines and native GTK flows with simulated results.

### Fixes

- Windows: the application no longer crashes when a sensitive copy expires
  (password after 20 s, recovery phrase after 60 s), nor when locking during the
  countdown. The clipboard is now emptied with no format at all instead of
  receiving an empty text, which GTK converted by dereferencing a null pointer.
- PDF audit report (Professional edition): the `heelonvault` password opens the
  document again. Since 2.0.0 its encryption combined SHA-256 with a format that
  mandates MD5, so no PDF reader could open it. It now uses standard AES-256
  encryption (PDF 2.0), with the same editing restrictions.

### Security and dependencies

- Fixed RUSTSEC-2026-0381, 0382, 0383 and 0385 in both lockfiles: `ctutils`
  0.4.5, `rustls-webpki` 0.103.16, `webpki-root-certs` and `webpki-roots`
  1.0.11. The fixes address constant-time operations and rejection of distrusted
  emSign certificate chains; no advisories ignored.
- Refreshed compatible dependencies, including Tokio 1.54.1, UUID 1.29.0, ICU
  2.4.0 and webbrowser 1.2.5; migrated the `rstest` test dependency to 0.28.0.
- `crypto-common` 0.1.7 requires `generic-array` 0.14.7 on the legacy branch
  used by SQLx. `matchit` remains at 0.8.4, the exact version required by Axum;
  no upstream constraints bypassed.
- Security lint pass (`cargo clippy-secure`) clean and enforced in CI: tests and
  the build script no longer use `unwrap`, `expect` or `panic!`, and fail with a
  contextual error instead. The remaining exceptions are limited to third-party
  macro expansions (`#[tokio::test]`, `static_loader!`) and documented in place.
- Aligned the Core, App, URL checker and Premium versions. Updated the SBOM and
  license inventory.
- No changes to the public API, database schema, encrypted formats, backups or
  signed reports. Minimum Rust version unchanged.

---

## [2.1.0] — 2026-10-18

### Security center

- Added a Community security center with local cross-vault analysis, grouped
  password reuse, shared strength diagnostics, expiration within 30 days,
  invalid data and URL warnings. Results distinguish affected items from
  findings and expose incomplete coverage.
- Added a native GTK page with metric filters, vault selection, prioritized
  expandable findings and progressive display in batches of 50. Opening an item
  rechecks vault access; returning from the editor refreshes diagnostics.
- The shared zxcvbn-based estimator now drives stored-password diagnostics and
  the strength widget. API tokens, SSH keys and documents are excluded from
  password strength/reuse checks. Master-password acceptance policy is
  unchanged.
- The editor assesses URL syntax/protocol locally. Each optional online DNS/TLS
  check requires explicit consent and connects only to a validated public host,
  without sending paths, queries, credentials or HTTP requests. Certificate
  validation is not a site-safety verdict; no reputation provider is enabled.
- Added the internal, unpublished `heelonvault-url-check` crate. Core remains
  network-free. No database migration, encrypted payload or backup format
  changes; public Core additions are semver-additive.
- Added diagnostic, real SQLite permission/revocation, TLS fixture and native
  GTK smoke tests. Locking cancels analysis, invalidates pending results and
  clears the editor/diagnostic view.

### Profile & Security

- **Security fix.** Without a Professional license, an administrator could open
  user and team management from the profile (the sidebar did check the license).
  Rights now come from a single source (edition from the license × role): the
  Users and Teams pages are no longer built without a license, and the Premium
  services themselves refuse access-granting operations. Revocations remain
  possible.
- **Fix.** Changing the master password trimmed leading and trailing spaces,
  unlike the login screen: a password ending with a space could become
  impossible to type. Passwords are now used as typed, and the 16-character
  minimum is checked before submitting.
- Redesigned page: one column read top to bottom, one row per setting. "Account
  protection" header (2FA, PIN, automatic lock), then Account, Sign-in and
  protection, Session, Preferences, Data and Administration. One primary button
  per action; complex actions expand in place.
- Language applied as soon as it is selected; current password only asked for
  when the email address changes; "Never" for automatic lock confirmed before it
  is applied; `.hvb` export only shown to administrators, the only ones allowed
  to use it.
- On the Community edition, an administrator sees what the Professional license
  adds, with no action leading to those features.
- Fixed the first-run wizard hint: "12 characters and 4 categories, or 14
  characters and 3 categories".

### Interface

- Refined visual identity: one palette built around the HeelonVault teal,
  distinct semantic colours (success, warning, danger, info) and a consistent
  corner-radius scale. Warnings no longer use the brand colour.
- Depth and finish: soft two-layer shadows on cards and panels, short hover
  transitions, focus ring shown for keyboard navigation only.
- Bundled HeelonVault icon set: identical rendering on Linux, Windows and macOS
  whatever the system theme.
- Sidebar: the active entry is marked with an accent bar; the "Security center"
  entry shows an icon, the number of items to review and a "New" pill until
  first opened. Selection follows the brand colour instead of the system accent.
- Security center: shield coloured by the state of the last analysis, metric
  cards with icon and counter, findings with icon and severity chips. List
  badges use the same scale ("Weak" in red, "Duplicate" in amber).
- French texts fully accented and proofread.

---

## [2.0.2] — Shipped with 2.1.0

> Not released separately: these fixes ship with 2.1.0. No changes to the public
> API, database schema or backup formats.

### Dependencies and supply chain

- Pinned the development and release toolchain to Rust 1.99.1 in both
  repositories. The minimum supported Rust version remains 1.98; CI separately
  checks compilation of all targets and features under 1.98.0.
- Updated `rustls` to 0.23.46 and `quinn-proto` to 0.11.19 in both Cargo graphs:
  fixes RUSTSEC-2026-0338, 0340, 0343 and 0346 through 0349 without advisory
  exclusions.
- Updated compatible dependencies, then migrated BIP39 from 2.2.2 to 3.0.0.
  Known vectors and an encrypted backup with its verifier, captured before
  migration, protect compatibility with existing recovery phrases. No backup
  format or public API changes.
- CI: refreshed GitHub actions and tools; audits of both lockfiles, all-feature
  Premium checks and supply-chain warnings treated as errors. Checks use native
  tools rather than a container requiring its own Rust installation.
- Regenerated the SBOM and verified reproducibility; the plan and results are
  documented internally.

### Linux system install (`scripts/install.sh`)

- Transactional update: the new version is prepared in `/opt/heelonvault.new`,
  then swapped with the current install; any error after the swap automatically
  restores the previous version. System dependencies are installed before
  anything is modified.
- Stale binaries are refused (version different from the sources or older than a
  source file changed since the build); the most recent binary between
  `target/release` and the repository root is used, `HEELONVAULT_BINARY` points
  to another one (useful with `CARGO_TARGET_DIR`).
- Updating while HeelonVault is open is refused.
- Consistent backups (`sqlite3 .backup`) with an integrity check, instead of a
  raw file copy; `sqlite3` added to the Ubuntu/Debian dependencies.
- The current profile (Personal or Enterprise) is offered as the default;
  installed and new versions are shown (`/opt/heelonvault/VERSION` file).
- `heelonvault --version` prints the version and exits without starting the
  application.

---

## [2.0.1] — 2026-10-02

> Patch release: no change to the public API of `heelonvault-core` nor to the
> database schema.

### Fixes

- Linux AppImage: the database and logs were created in `data/` and `logs/`
  under the launch directory (with the development-mode database name,
  `heelonvault-rust-dev.db`). The launcher now uses
  `~/.local/share/heelonvault/heelonvault-rust.db` and
  `~/.local/state/heelonvault/logs/`, like the system install. On first launch,
  a database created by the 2.0.0 AppImage (launch directory or home directory)
  is copied to the new location; the original is kept.
- Secret types (Password, API token, SSH key, Secure document) were displayed as
  a technical key (`secret-type-…`) in the list and the trash: the translations
  were missing.

### UI — no more text hardcoded in the code

- Every UI text now goes through the FR/EN translation catalogs: trust console
  and "Certify & Export" menu, signed audit report messages, password strength
  meter, Pro Santé Connect sign-in, license badge and seal, empty list states,
  editor, CSV import preview, PIN badge, shared vault roles. They follow
  language changes without a restart, including the license badge and the
  certification menu.
- The license badge is no longer passed around as text and parsed back to find
  the customer name: it is rendered in the active language at display time.
- New tests: the FR and EN catalogs define the same keys, and every key used by
  the UI exists in both.

### License

- `heelonvault-premium` is declared proprietary
  (`LicenseRef-Heelonys-Proprietary`) instead of Apache-2.0, which shows in the
  SBOM and the third-party license inventory. Its source can be opened for
  reading to a customer's security teams for audit, under a non-disclosure
  agreement; the documentation says so.

### Documentation

- New user-facing "Installation and quickstart" guide (MSI, DMG and AppImage
  packages, SHA-256 verification, first launch, data location, license,
  uninstall). The former developer content moved to
  `docs/internal/DEVELOPMENT*.md`.
- Maintainer-only documentation (development, release, Windows packaging, CI
  plan, specifications, graphic guidelines, manual QA) is grouped under
  `docs/internal/`, which is not published on the documentation site.
- Update guide rewritten (package updates, Linux system install, rollback,
  migration from the Python version). Architecture, security, README and
  contribution guide aligned with the current code; version numbers removed from
  documents.
- User guide screenshots display again (`docs/images/user-guide/`).
- Signed SBOM link fixed: it is published on the GitHub releases.
- Premium page and guides: Pro Santé Connect sign-in is described as in
  development (identity is verified, linking to a local account is not available
  yet).

### Repository cleanup

- Removed: `scripts/run.sh` (superseded by the launcher generated by the system
  install and by `scripts/run-dev.sh`), the top-level `tests/` directory (stale
  copies of tests living in `crates/`, never compiled),
  `scripts/create-github-issues-1.1.0.sh`, and the never-used
  `LicenseStatusWidget` module.

---

## [2.0.0] — 2026-10-02

> Stable release. It follows the [1.2.0-rc.1](#120-rc1--2026-09-01) pre-release,
> includes all of its content, plus the changes below. The version moves to
> 2.0.0 because the public API of the `heelonvault-core` crate published on
> crates.io is no longer compatible with 1.1.0 (see "Breaking changes"); the
> product, the crate and `heelonvault-premium` share the same version number.

### Security — the UI no longer keeps any plaintext secret

- The secret list no longer keeps decrypted passwords in memory. Previously
  every refresh decrypted the whole vault and kept plaintext values (`String`s
  never wiped) in the display data and in each card's copy handler for the whole
  session.
- On load, each value is decrypted only long enough to compute the strength
  verdict and a SHA-256 fingerprint for duplicate detection, inside the loader
  thread; the plaintext stays in a `SecretBox` (wiped on drop) and fingerprints
  never leave that thread. Only booleans (`has_secret`, `is_weak`,
  `is_duplicate`) reach the UI.
- **On-demand copy**: copying a password (button or `Ctrl+C`) re-opens the vault
  (`open_vault_for_user`, so access is re-checked: a revoked share can no longer
  be copied), decrypts that single secret, copies it, then wipes it. The button
  is disabled during the operation (double-click guard, keyboard included); a
  message is shown when the session is locked or the copy fails.
- The master key copy handed to the loader is now wiped (`Zeroizing`).
- **Clipboard exposure indicator** in the header bar: a clipboard icon inside an
  amber ring that burns down over the actual clearing delay (20 s for a password
  or login, 60 s for the recovery phrase). The tooltip says what is exposed
  (password, login, recovery phrase) and the countdown; when idle: "No secret
  exposed by HeelonVault". Clicking clears the clipboard at once. The indicator
  never claims that no secret is in memory.
- A lock (manual, automatic or logout) happening while an on-demand copy is
  being decrypted no longer sends the password to the clipboard afterwards: the
  session is checked again once decryption is over, and the "Session locked"
  message is shown.
- When another application replaces the clipboard, the sensitive value held by
  HeelonVault is wiped at once instead of at the end of the delay.
- Switching between card and list views rebuilds the widgets from the last load
  (metadata only): no query, no decryption, no "Loading" screen. Usage counters
  bumped since the load are kept.

### UX — list view, first launch and online help

- **Card or list view**: two buttons in the list status bar switch between the
  card grid and a compact list with aligned columns (type, title, login, domain,
  key badges, quick actions). Filtering, sorting, search, counters and keyboard
  shortcuts are unchanged; switching is instant (no reload). The choice is
  persisted in `ui_view_preferences.json` (installation-wide preference).
- **First launch**: after the bootstrap wizard, the application returns to the
  sign-in screen instead of quitting; the new username is pre-filled and
  "Account created, please sign in." is displayed. No session is opened
  implicitly: the account key produced by the bootstrap is wiped from memory.
- **Online help**: "?" button in the header bar
  opening <https://doc.heelonvault.heelonys.fr> (tooltip translated FR/EN).
- **Secret cards**: login and domain on two lines with icons.

### Fixes

- Bootstrap: closing the wizard after a successful initialization was treated as
  a cancellation and quit the application (state flag not shared with the
  `close_request` handler).
- The active sort button is highlighted again (the
  `vault-secret-sort-button-active` CSS class was never applied).
- Cards: in English, weak passwords were shown with the green "strong" badge
  (colour derived from the French label). Strength is now a boolean, translated
  only for display; "Health", "Incomplete", "Shared" badges and quick-action
  tooltips are translated FR/EN.

### Breaking changes — `heelonvault-core` crate API

Reported by `cargo-semver-checks` against 1.1.0 as published on crates.io. They
only affect code using the crate; the application and existing databases are not
affected (no migration since 1.2.0-rc.1).

- Removed: `admin_service::bootstrap_first_admin`,
  `user_service::{MasterKeyRotationPolicy, MasterKeyRotationRequest,
  MasterKeyRotationReport, RotationValidationMode}`;
  methods `BackupService::{export_backup, import_backup}` and
  `UserService::rotate_master_key_hardened` removed or changed.
- New required methods on public traits: `UserRepository` (recovery phrase
  envelope and verifier), `VaultRepository::create_vault_with_envelope`,
  `SecretService::{record_viewed, record_field_copy}`,
  `UserService::{upgrade_legacy_credentials, account_needs_recovery_key}`,
  `BackupService::{build_recovery_verifier, verify_recovery_phrase}`.
- `BackupApplicationServiceImpl::new` takes one more parameter;
  `BootstrapResult` gains the `recovery_phrase` field.
- New variants:
  `AuditAction::{SecretViewed, SecretPasswordCopied, SecretFieldCopied}`,
  `AppError::{Recovery, SingleAccountVault}`.
- `AppError`, `AccessDeniedReason`, `RecoveryFailure` and `AuditAction` are now
  `#[non_exhaustive]`: a `match` outside the crate needs a `_` arm. In return,
  adding a variant is no longer a breaking change.

### Infrastructure — versioning guardrails

- CI: `cargo-semver-checks` compares the `heelonvault-core` API with the latest
  version published on crates.io and fails when a break is not paired with a
  major version.
- CI: `cargo publish --dry-run -p heelonvault-core` checks that the crate builds
  on its own, outside the workspace.
- `release_consistency` test: `heelonvault-core`, `heelonvault-app` and
  `heelonvault-premium` must carry the same version, and premium must depend on
  that version of `heelonvault-core`.
- Release procedure documented in [RELEASING.en.md](internal/RELEASING.en.md).

---

## [1.2.0-rc.1] — 2026-09-01

> Release note: `v1.1.0` (and `v1.1.0-rc.1`) is frozen. Changes below are scoped
> for `v1.2.0`.

### Infrastructure — MSRV Rust 1.96 → 1.98

- Aligned `rust-version` to `1.98` across all 4 workspace members
  (`heelonvault-core`, `heelonvault-app`, `sqlx-shim`, `heelonvault-premium`).
- Confirmed `rust-toolchain.toml` (core and premium) at `1.98.0`.
- Synced documentation (README FR/EN, Windows packaging runbook) to Rust 1.98.

### Dependencies — supply-chain hardening

- `crossbeam-epoch` 0.9.18 → 0.9.20: fixes RUSTSEC-2026-0204 (invalid pointer
  dereference in `fmt::Pointer`).
- `webbrowser` 1.2.1 → 1.2.4: fixes RUSTSEC-2026-0257 (Unix `BROWSER` argument
  injection) — relevant to the PSC flow's browser launch.
- `event-listener` 5.4.1 → 5.4.2: fixes RUSTSEC-2026-0221 (`!Send` tag leak via
  `StackSlot`).
- `chacha20` 0.10.0 → 0.10.2 and `spin` 0.9.8 → 0.9.9: replaced yanked versions.
- `cargo audit`: 0 vulnerabilities, 0 warnings (previously 2 vulnerabilities + 3
  allowed warnings). `cargo deny check advisories`: ok.

### Infrastructure — Edition 2024 and Rust 1.96

- Migrated workspace crates to `edition = "2024"`.
- Aligned `rust-version` to `1.96` for `heelonvault-core`, `heelonvault-app`,
  and `sqlx-shim`.
- Added `rust-toolchain.toml` (`1.96.0`) to keep local and CI build/lint
  environments consistent.
- Applied Rust 2024 compatibility hardening: replaced premium test-time
  `std::env::*_var` mutation patterns with explicit configuration wiring (no
  global environment mutation).
- Reached zero clippy warnings with 1.96 under `-D warnings` across core/premium
  scope.

### Dependencies

- Updated `Cargo.lock` dependencies to latest Rust 1.96-compatible versions.
- Updated the git reference of `heelonvault-premium` consumed by the core app.
- Supply-chain validation preserved: `cargo audit` (exit 0) and
  `cargo deny check advisories` (ok).

### Linux installation — migration hardening

- `scripts/install-core.sh` now validates the copied migrations payload in
  `/opt/heelonvault/migrations`: `.sql` filename parity plus file-by-file
  content parity.
- Generated `run.sh` now exports
  `HEELONVAULT_MIGRATIONS_DIR=/opt/heelonvault/migrations` to enforce a stable
  production migration path.
- Installation now fails fast if the migrations directory is missing or empty.

### Infrastructure — Open Core polyrepo split (Phase 5f)

- `heelonvault-core v1.1.0` published to
  [crates.io](https://crates.io/crates/heelonvault-core): the core library is
  now a public, reusable artifact.
- `heelonvault-premium` extracted into a separate private repository
  (`ppaperso/HeelonVault-Premium`): premium code is no longer exposed in the
  public repository.
- `heelonvault-app` references premium as an optional git dependency; the
  community build (`cargo check --workspace`) never fetches the private repo.
- `Cargo.toml` (workspace root): local patches configured for joint development
  (no network required locally).
- VSCode workspace updated to multi-root mode (HeelonVault +
  HeelonVault-Premium).

### Infrastructure — SQLx 0.8 → 0.9 upgrade and RSA elimination (Phase 5e)

- `sqlx` dependency updated from `0.8` to `0.9` in `heelonvault-core` and
  `sqlx-shim` (API-compatible, no application code changes).
- **RUSTSEC-2023-0071 eliminated**: the `rsa` crate (timing side-channel on
  PKCS#1 v1.5 decryption) was a transitive dependency of sqlx 0.8; it is no
  longer present in the dependency tree.
- `cargo audit`: 0 active vulnerabilities (431 dependencies scanned).

### Infrastructure — MSRV 1.94 → 1.95

- `rust-version = "1.95"` aligned across all 4 workspace members
  (`heelonvault-core`, `heelonvault-app`, `heelonvault-premium`, `sqlx-shim`).
- Stable toolchain updated to `1.95.0` (rustc 59807616e, 2026-04-14).
- No new Clippy lints introduced by 1.95.0.

### Dashboard UX — cards and keyboard productivity

- Secret cards now follow a clearer mouse/keyboard flow:
  - single click = select,
  - double click = open editor.
- Removed edit/delete controls from cards to reduce visual noise; maintenance
  actions now go through dedicated screens.
- Card ordering is now usage-driven (`usage_count` descending) to prioritize
  frequently used secrets.
- Added/refined card badges: strength, incomplete, duplicate, usage.
- Global shortcuts on the active card: `Ctrl+C` (copy secret), `Ctrl+L` (copy
  login), `Ctrl+U` (open URL).

### Health-related secrets — manual marker and local detection

- Added persistent "Health data access" marker in the create/edit form.
- Added high-confidence local auto-detection to classify relevant health secrets
  without user configuration.
- Added quick search shortcut `#sante` to target marked/detected health secrets.
- Added a "Sante" badge on matching cards for faster visual identification.

### PIN status badge and session countdown timer

- Added a clickable **"PIN active"** badge in the title bar, kept in real-time
  sync with the PIN cache state.
- Three progressive visual states based on remaining session time:
  - **Nominal** (> 2 h): standard semi-transparent white badge.
  - **Warning** (≤ 2 h, > 15 min): amber border and text — visual cue that
    session renewal is advisable.
  - **Critical** (≤ 15 min): amber-filled badge, text changes to "PIN · Xm",
    2-second `pulse` animation.
- Permanent tooltip on the badge: _"PIN-secured session — Expires in Xh Ym"_.
- 60-second GLib timer managed by an inner closure (`glib::timeout_add_local`):
  cleanly cancelled via `SourceId::remove()` on every exit path (logout, cache
  exhaustion, quit).
- Hermetic lifecycle: badge and timer are reset immediately on every exit path;
  double-remove is prevented by setting `SourceId` to `None` before returning
  `Break`.
- Added `PinCache::remaining(hard_timeout) -> Duration` method (returns `ZERO`
  if already expired).
- Fix: badge text was unreadable against the dark title-bar background (CSS
  rules for `headerbar button.header-pin-badge label`).
- Fix: badge remained "PIN active" after automatic cache expiry (synced via
  `on_pin_state_cb`).
- Fix: missing "Quit application" button on the PIN unlock dialog.
- FR/EN localization: new key `pin-tooltip-secure`.

### PIN Quick-Unlock

- New `pin_cache_service`: in-memory master-key cache protected by Argon2id (8
  MiB, t=3) + AES-256-GCM, never persisted to disk.
- `pin_setup_dialog`: PIN activation and deactivation from the user profile view
  (4–8 digits).
- `pin_unlock_dialog`: PIN entry dialog displayed when the auto-lock fires.
- Auto-lock integration: a logout now triggers a PIN lock (when a PIN is set)
  instead of a full disconnect, preserving the session in memory.
- Security: 3 attempts maximum per cache, 12-hour hard timeout, `user_id`
  binding (prevents cross-session replay), random AES-GCM nonce per activation,
  `zeroize` wipe on `Drop`.
- Full FR/EN localization for all PIN messages (entry, error, limit, timeout,
  enable/disable).

### Memory hardening — master key lifecycle (memory PR #1)

- `try_pin_unlock` now returns `Zeroizing<Vec<u8>>`: the zeroize guarantee is
  enforced by the type system.
- `on_unlocked` callback redesigned as `Option<Zeroizing<Vec<u8>>>`: `Some(key)`
  on success, `None` on cache exhaustion — eliminates the `Vec::new()`
  sentinel-value idiom.
- Removed the `key.to_vec()` in `try_pin_unlock` that silently stripped the
  zeroize guarantee.

### Master key rotation (hardening)

- `user_service`: hardened `rotate_master_key_hardened` flow enabled with
  pre/post rotation validation.
- Owner/shared vault key-envelope rewrap now applied through an atomic SQL
  mutation.
- Sample-secret validation is wired into `VaultAndSampleSecret` mode.
- Manual verification confirmed: master key change succeeds in real application
  runtime.
- Automated verification confirmed: broad `cargo test` run is green.

### CSV import UX (premium)

- `profile_view`: redesigned CSV import into a 3-step user flow:
  - file preview (detected/importable/manual-review rows),
  - visible progress during import,
  - final detailed summary including rows that require manual follow-up.
- `import_service`: switched to row-level fault tolerance with a structured
  summary report (`imported`, `failed`, per-row details) instead of one opaque
  global failure.
- `ui/dialogs/import_progress_dialog`: new dedicated import progress dialog.
- Full FR/EN localization for new import messages (preview, progress, summary,
  error details).

### Legacy migration v0.4 -> v1.1

- Added `scripts/export-legacy-v0.4-to-csv.py` to export legacy databases to a
  CSV format compatible with v1.1 import.
- Supports legacy layouts via `--profile`, `--workspace-uuid`, or explicit
  `--db-path` + `--salt-path`.

### v1.1.0 technical debt (issues #5, #6, #7, #8, #9)

- `main`: moved `env::set_var("GSK_RENDERER", "gl")` before Tokio runtime
  initialization.
- `import_service`: removed the global `clippy::disallowed_methods` bypass and
  hardened CSV parsing (explicit required-field extraction with typed validation
  errors).
- `main`: split orchestration into focused units (startup flags, runtime/UI
  execution, service builders) to reduce complexity and duplication.
- `team_service`: decomposed `share_vault_with_team` and `rotate_vault_key` into
  internal helpers (member-key resolution, share persistence, audit recording).

### API documentation (issue #10)

- Added/completed `///` docs on public service traits (`vault_service`,
  `secret_service`) to clarify preconditions, error paths, and security
  contracts.

### Validation

- Automated validation run after refactor: `cargo test --workspace` and
  `cargo clippy --workspace --all-targets -- -D warnings`.

### Search UX — multi-vault toggle and premium help popover

- `shell.rs`: added **MultiVault** toggle button to the left of the search bar;
  replaces the previous auto-detection mode-switch.
- Fix: removed `selectable(true)` from the help popover label — it blocked focus
  return to the main window after a right-click (apparent freeze).
- Fix: `parse_search_terms` — `field: value` syntax (space after colon) now
  behaves identically to `field:value`.
- Redesigned help (`?`) popover: three structured sections (`caption-heading` +
  `dim-label` + `monospace`), `help-browser-symbolic` icon, fixed 348 px width,
  `autohide(true)`.
- Refactor: `ContentShell` struct with a centralized `refresh_i18n` closure;
  `new_body.inc` delegates all shell i18n updates through a single call.
- Structured FR/EN i18n keys: `main-search-help-no-prefix-title`,
  `main-search-help-no-prefix-body`, `main-search-help-prefix-title`,
  `main-search-help-fields`, `main-search-help-examples`,
  `main-search-help-fuzzy`.

### Dependency security (issue #13)

- Updated the transitive TLS chain in `Cargo.lock`: `rustls-webpki` `0.103.10`
  -> `0.103.13`, `rustls` `0.23.37` -> `0.23.40`.
- Lockfile verification: vulnerable `rustls-webpki 0.103.10` is no longer
  present.
- Post-fix validation executed: `cargo check`,
  `cargo test --locked --all-targets --no-run`,
  `cargo clippy --all-targets --all-features -- -D warnings`.
- Expected security impact: fixes the high Dependabot alert and the two related
  low alerts for `rustls-webpki` once pushed to `main`.

## [1.1.0] — 2026-05-13

### Authentication and 2FA security

- Hardened password change flow: old/new password comparison now uses
  constant-time equality in `auth_service`.
- Hardened login failure accounting: invalid passwords now correctly increment
  `auth_policy.failed_attempts` in the login path.
- Added server-side TOTP replay guard: a code that was already accepted cannot
  be reused immediately in the same time window.

### Brute-force mitigation and lock UX

- Added progressive retry backoff in `auth_policy_service` (bounded exponential
  growth), complementing the existing lock window behavior.

### CSV import hardening

- Added security limits for CSV import: max file size, max row count, and max
  field length.
- Added strict URL validation for import: only `http://` and `https://` schemes
  are accepted.

### Sensitive file permissions

- Backup exports (`.bak` and `.hvb`) now apply owner-only permissions (`0600` on
  Unix).
- Restored SQLite files now apply owner-only permissions (`0600` on Unix).

### Tests

- Added unit tests for:
  - identical password change rejection,
  - CSV URL validation,
  - auth policy backoff calculations.
- Full validation run completed: `cargo test` passes after changes.

## [1.0.4] — 2026-04-14

### Dependency security

- Fixed the `rand` Dependabot advisory path: removed vulnerable `rand 0.8.5`
  from the resolved graph and pinned `rand 0.9.3`.
- Migrated BIP39 recovery-key generation to explicit `getrandom` entropy,
  without relying on `bip39/rand` feature wiring.
- Moved off the `sqlx` aggregator crate to a SQLite-only shim
  (`crates/sqlx-shim`) to remove unnecessary `sqlx-mysql` / `sqlx-postgres`
  transitive dependencies from lockfile and SBOM.

### SBOM, attestation, and release

- Productionized CycloneDX 1.4 SBOM flow: local generator
  `scripts/generate-sbom.sh`, CI freshness gate (`check-sbom`), and release
  publication job (`generate-sbom-artifact`).
- Release now publishes `sbom.cyclonedx.json` + `sbom.cyclonedx.json.sha256`
  with build provenance attestation (`actions/attest-build-provenance@v4`).
- Harmonized Linux/Windows/macOS release jobs with checksums and GitHub Release
  uploads via `gh` CLI.

### CI/CD and macOS reliability

- Fixed macOS `.app/.dmg` packaging path issues (GDK-Pixbuf staging, Homebrew
  symlink resolution, DMG checksum via `shasum -a 256`).
- Added explicit `gdk-pixbuf` Homebrew dependency in macOS CI/release workflows.
- Removed remaining Node 20 deprecation warnings by dropping Homebrew caching
  step based on `actions/cache@v4` in macOS jobs.

### Documentation and compliance

- Updated `README.md` / `README.en.md` to 1.0.4 and documented signed SBOM
  publication.
- Realigned `THIRD_PARTY_LICENSES.md` and `sbom.cyclonedx.json` with the final
  dependency graph.

## [1.0.3] — 2026-04-10

### UI refactoring

- Finalized the split of large Rust screens into dedicated modules for
  `login_dialog`, `main_window`, `profile_view`, and related flows.
- Kept the maintainability constraint satisfied: no active UI Rust file above
  800 lines.
- Extracted sizing helpers and UI subcomponents to reduce local coupling and
  clarify responsibilities.

### Technical cleanup

- Removed unreferenced intermediate split files left behind during the refactor.
- Verified that `assets/images/user-guide` images remain documentation-only
  assets and are not unintentionally bundled at runtime.

### Validation

- Validated the release state with `cargo check`, `cargo clippy`, `cargo test`,
  and `cargo fmt --all -- --check`.

### Version

- Bumped application and documentation version to **1.0.3**.

## [1.0.1] — 2026-04-06

### Product documentation

- Added a **bilingual user guide** (`docs/USER_GUIDE.md` and
  `docs/USER_GUIDE.en.md`) with an end-user manual tone.
- Integrated real UI screenshots across screen-by-screen sections (bootstrap,
  login, dashboard, secret creation forms, profile/security, import/export,
  user/team administration, trash).
- Structured the guide with a table of contents and formal screen/capture
  numbering.

### CI/CD and Linux packaging

- Added a shared smoke test (`scripts/smoke-test.sh`) with `--install/--remove`,
  permissions checks, and desktop-entry validation.
- Hardened CI/Release workflows: Rust cache, Fedora container job, external
  `.sha256` checksum asset, build provenance attestation, and core script
  inclusion in `dist/`.

### Version

- Bumped application and documentation version to **1.0.1**.

## [1.0.0] — 2026-04-02

### Stable release

- Official move to **1.0.0** (stable release), removing the beta suffix from the
  application version and reference documentation.

### PDF audit report

- Simplified premium visual header: removed the gold framed panel.
- New black primary title: **REGISTRE DE TRAÇABILITÉ DES ACCÈS**.
- Signed audit log exported as an actionable table (date, action, actor, target,
  detail).

### Traceability and readability

- Actor identity resolution now prefers display name / username in exports.
- Audit targets enriched with vault names and secret titles when available.
- `secret.created` event now includes secret title in audit detail payload.

## [0.9.4-beta] — 2026-04-01

### License

- Switched from proprietary Source-Available license to **Apache 2.0**: free to
  use, modify, and redistribute; HEELONYS copyright and brand retained.

### Application license system (LicenseService)

- Ed25519 signature verification for signed license files
  (`~/.config/heelonvault/license.hvl` in dev, `/etc/heelonvault/license.hvl` in
  prod).
- JSON format with `payload` field (JSON object or serialized string) and
  `signature` (128-char hex or base64).
- Automatic fallback to **Community** license when no file is present or
  verification fails.
- Automatic tolerance of whitespace and `0x` prefix in hex values
  (`sanitize_hex_input`).
- Audit log entries `LicenseCheckSuccess` / `LicenseCheckFailure` at application
  startup.

### License badges in the UI

- **"Licence free"** / **"Licence pro — CLIENT"** badge in the login hero
  section, visible before authentication.
- License badge in the main-window header bar (next to the BETA badge).
- High-visibility CSS style `.login-license-badge` (teal gradient).
- i18n keys `license-status-community`, `license-status-professional`,
  `license-status-invalid` added in FR and EN.

---

## [0.9.3-beta] — 2026-03-31

### Security dashboard

- Security dashboard window rendered via WebKitGTK (WebView-first, no GTK
  fallback blocks).
- Global vault score computed in real time with `zxcvbn` evaluation.
- Dedicated FR and EN translations for all dashboard labels and states.

### Login history

- Each successful login is recorded in the `login_history` table (migration
  0007).
- History displayed in the `Profile & Security` view.

### TOTP 2FA activation

- Guided TOTP activation via QR code in `Profile & Security`.
- Mandatory first-code verification before activation is confirmed.
- TOTP secret stored encrypted in the database (migration 0009).

### Fixes and robustness

- Secret restore from trash: atomic transaction with automatic parent vault
  restore when needed (avoids "invisible secret" state).
- Vault resolution fixed in the multi-vault secret edit dialog.
- Password envelope persistence corrected on reload.

---

## [0.9.2-beta] — 2026-03-27

### Internationalization and UX

- Login language selector replaced with FR/EN flags.
- Fixed a UI freeze during language switching on the login screen.
- Harmonized live i18n refresh across main-window global areas (sidebar,
  tooltips, placeholders, stack titles).
- User language preference now persists and applies live from
  `Profile & Security`.

### Installer, CI/CD, and release reliability

- Installer hardened with explicit validation of critical artifacts (`run.sh`,
  desktop entries).
- Dual desktop-entry installation (`com.heelonvault.rust.desktop` and
  `heelonvault.desktop`) for environment compatibility.
- Installer smoke test added to the release workflow.
- Dedicated CI pipeline (`.github/workflows/ci.yml`): formatting, lint, build,
  test compilation, desktop validation, smoke test.

### Bootstrap wizard, recovery key, and secure backup

- 3-step first-admin setup wizard in the login dialog: identity → oath (24-word
  phrase) → pending.
- 24-word BIP39-style mnemonic phrase generated at bootstrap via
  `BackupService::generate_recovery_key()`.
- Mandatory spot-check of 2 randomly drawn words before confirmation.
- Clipboard copy with automatic wipe after 60 seconds.
- Recovery key re-export available from `Profile & Security` for any admin.
- `BackupApplicationService`: RBAC access control on `.hvb` export and import
  operations.
- Audit log introduced (table `audit_log`, migration 0013).

### Team sharing, RBAC, and admin UX

- Fixed team vault sharing: member key now derived from `password_envelope` when
  no explicit key is provided.
- Fail-fast protection: explicit failure when no member receives a vault key.
- Explicit vault picker added to the team sharing dialog.
- ADMIN badge in the header next to the connected identity.
- Owner-side shared-state visibility for owned vaults.
- FR badge labels normalized to uppercase.
- i18n cleanup: removed obsolete `main-vault-shared-badge` key.

### Bilingual documentation

- FR/EN coverage across all operational Markdown documentation.
- Central bilingual documentation index in `docs/README.md`.

---

## [0.9.1-beta] — 2026-03-01

### Initial Rust architecture

- Full migration from Python to Rust (GTK4 + libadwaita).
- Service/repository/model layer in Rust with `sqlx` and 9 initial migrations.
- Argon2id authentication, AES-256-GCM encryption, TOTP RFC 6238.
- Multi-user with isolated vaults per user.
- Multi-field search with Unicode normalization.
- Rotating structured JSON logs via `tracing`.
- Security Clippy policy (`clippy.toml`) forbidding `unwrap()`/`expect()` on
  sensitive paths.
