# Updating and Deployment

Language: EN | [FR](UPDATE_GUIDE.md)

This guide explains how to move to a new HeelonVault version and, for
administrators, how to perform a Linux system-wide install. For a first install
on a computer, see [QUICKSTART.md](QUICKSTART.md).

## Before any update

### Get notified about a new release

Enable **Profile & Security > Application updates > Check automatically** to
check the latest stable GitHub release at startup, at most once every 24 hours.
No automatic request is made without consent. **Check now** performs a one-off
check even with that option disabled.

The **Explore release** banner opens official notes and downloads in your
browser; **Later** hides it for the application session. An unavailable
connection is never presented as an absence of updates. GitHub receives the IP
address but no vault, account or license data. The application neither installs
nor verifies packages: the following steps remain necessary.

### Prepare the installation

1. Make an **encrypted `.hvb` export** of your vaults from **Profile &
   Security > Data management**, and keep it off the computer.
2. Note the installed version (header of the [changelog](CHANGELOG.en.md)) and
   read the sections of the versions in between, especially "Breaking changes".
3. Close HeelonVault.

Database schema changes are applied **automatically** on the first launch of the
new version. They cannot be undone: going back to an older version requires
restoring a backup made before the update.

Security dependency updates do not, by themselves, require recreating vaults,
changing your master password or replacing your recovery phrase. Check the
changelog for any release-specific steps. Install the corrected package on each
computer: replacing files does not update an already running process.

## Updating a computer

Download and verify the new package as for a first install
([sections 1 and 2](QUICKSTART.md#1-download) of the quickstart), then:

<!-- markdownlint-disable MD013 -->

| System | Procedure |
| ------ | --------- |
| Windows 11 | Run the new `.msi`. It replaces the installed version; no need to uninstall first. An `.msi` older than the installed version is refused. |
| macOS | Distribution temporarily paused: no new DMGs. Older packages are not recommended for production; see [macOS status](QUICKSTART.md#macos). |
| Linux (AppImage) | Replace the old `.AppImage` file with the new one, then make it executable (`chmod +x`). |

<!-- markdownlint-enable MD013 -->

Replacing the application does not touch your data: it lives in a separate
folder (see [Where is my data?](QUICKSTART.md#6-where-is-my-data)).

### AppImage: data created with version 2.0.0

The 2.0.0 AppImage stored its database in a `data/` folder relative to the
folder it was launched from (often the home folder:
`~/data/heelonvault-rust-dev.db`). Later versions use
`~/.local/share/heelonvault/heelonvault-rust.db`. On first launch, if that new
file does not exist yet, the AppImage automatically **copies** the old database
found in the launch folder or in the home folder. The old file is left in place:
delete it yourself once you have checked your secrets.

### SSH key passphrases

Earlier versions stored an SSH key's passphrase unencrypted in the database. On
the first unlock after updating, HeelonVault encrypts it with the vault key,
before the unlock automatic backup. Vaults shared with you read-only are handled
when their owner signs in.

- Backups made **before** the update still contain these passphrases in clear:
  keep them protected, or delete them once you have checked your keys.
- An earlier version no longer shows these passphrases, and loses them if you
  save the key with it. To go back, restore the backup made before the update
  (see [Roll back](#roll-back)).

### Encrypted data format

Earlier versions encrypted each value without recording where it belongs. The
first sign-in after updating converts them, and an automatic backup may follow.
Your master password and recovery phrase do not change, and existing backups
stay readable.

- An earlier version **can no longer open** a converted database. To go back,
  restore the backup made before the update (see [Roll back](#roll-back)).
- Delete old copies of the database you no longer need: they stay in the older
  format.
- If a database holds several accounts, each one is converted when its owner
  signs in. An account still at the oldest format (master key derived from the
  password) in a multi-account database keeps its original envelope, though:
  its values are bound and re-checked at every sign-in, without moving to an
  account key.
- A recovery envelope at format v1 stays usable with your phrase, but is only
  converted to the new format when you type it again (reset through the
  recovery flow, or backup export after the phrase is verified).

### Legacy development TOTP secrets

Early development builds could seal a login TOTP secret with a public fixed
key. HeelonVault never tries that key as a fallback. If version 3.0.0 is still
installed, sign in once with it before updating: it attempts to migrate these
secrets at sign-in. Then check that the second factor works. If that sign-in is
impossible or the database still refuses the second factor, use the recovery
flow with the matching backup and phrase, then enable TOTP again. Do not reuse
the old QR code or Base32 secret.

## Linux system install

For administrators who want an install in `/opt/heelonvault` with
application-menu integration, or a shared database on a server. For a single
computer, the AppImage is enough.

The install scripts detect the distribution (Debian/Ubuntu family or
Fedora/RHEL/Rocky/AlmaLinux), install the system dependencies and offer two
profiles:

<!-- markdownlint-disable MD013 -->

| Profile | Database | Logs |
| ------- | -------- | ---- |
| **Personal** (default) | `~/.local/share/heelonvault/heelonvault-rust.db` | `~/.local/state/heelonvault/logs/` |
| **Enterprise** | `/var/lib/heelonvault/heelonvault-rust.db` | `/var/log/heelonvault/` |

<!-- markdownlint-enable MD013 -->

The Personal profile shares the AppImage's database: both can coexist.

### Install

Prerequisite: a `heelonvault-core` checkout at the desired tag and the binary
built in release mode, as your user (see the [development
documentation](internal/DEVELOPMENT.md)):

```bash
cargo build --release -p heelonvault-app

# Preview, without changing anything
sudo env HEELONVAULT_DRY_RUN=1 ./scripts/install.sh

# Install
sudo ./scripts/install.sh
```

The script picks the most recent binary between `target/release/heelonvault` and
the repository root. If `CARGO_TARGET_DIR` is set (sudo does not pass it on),
point to it:
`sudo env HEELONVAULT_BINARY="$CARGO_TARGET_DIR/release/heelonvault" ./scripts/install.sh`.
It **refuses a stale binary**: version different from the sources, or a source
file changed after the build, as after a `git pull`
(`HEELONVAULT_ALLOW_STALE_BINARY=1` to override).

It then checks the binary's integrity when a `heelonvault.sha256` file sits next
to it, copies the application and its migrations to `/opt/heelonvault`, and
generates the `run.sh` launcher and the `com.heelonvault.rust.desktop` menu
entry. `install-ubuntu.sh` and `install-rhel.sh` force a distribution family.

With the Enterprise profile, the script only sets up the shared paths: network
publishing (RDS, VDI, RemoteApp, bastion…) is up to you. Keep the database on
low-latency storage, ideally local to the server running the application.

### Update

Close HeelonVault, then from the checkout at the new tag:

```bash
cargo build --release -p heelonvault-app
sudo ./scripts/install.sh
```

The same command installs or updates. For an update, the script:

1. shows the installed version and the one replacing it, and offers the current
   profile (Personal or Enterprise) as the default;
2. refuses to go on while HeelonVault is open;
3. installs the system dependencies, then backs up the detected databases to
   `/var/backups/heelonvault`
   (`heelonvault_user_<user>_backup_YYYYMMDD_HHMMSS.db` or
   `heelonvault_enterprise_backup_YYYYMMDD_HHMMSS.db`) with a consistent copy
   (`sqlite3 .backup`) whose integrity is checked; an invalid backup stops
   everything;
4. prepares the new version next to the old one (`/opt/heelonvault.new`), then
   swaps them in a single operation;
5. on any error after the swap (icons, launcher, validation), **automatically
   restores the previous version**.

Up to step 4, a failure leaves the existing installation untouched. The script
never modifies the databases: only the application migrates them, on its first
launch.

Post-update check:

```bash
test -x /opt/heelonvault/heelonvault && test -x /opt/heelonvault/run.sh \
  && echo OK
stat -c "%a %n" ~/.local/share/heelonvault/heelonvault-rust.db   # expected: 600
```

### Roll back

```bash
# 1. Reinstall the previous version (checkout at the previous tag, matching binary)
sudo ./scripts/install.sh

# 2. Restore the backup made before the update
ls -lth /var/backups/heelonvault/
cp /var/backups/heelonvault/<backup>.db ~/.local/share/heelonvault/heelonvault-rust.db
```

### Uninstall

```bash
sudo ./scripts/remove.sh
```

Data and backups are only deleted if you explicitly confirm it.

## Migrating from the old Python version (0.4)

HeelonVault never reads or modifies the old Python application's data. To bring
it over, export it to CSV, then import that file from **Profile & Security >
Data management > Import data (CSV)**:

```bash
# Data in the default folder (~/.local/share/passwordmanager), given profile
./scripts/export-legacy-v0.4-to-csv.py --profile <profile> --output legacy_export.csv

# Or explicit paths (shared deployment, for example under /var/lib/heelonvault-shared)
./scripts/export-legacy-v0.4-to-csv.py \
  --db-path <path>/passwords_<profile>.db \
  --salt-path <path>/salt_<profile>.bin \
  --output legacy_export.csv
```

The CSV file holds your passwords **in clear text**: delete it securely as soon
as the import is done.
