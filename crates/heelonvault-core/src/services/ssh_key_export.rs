//! Export of an SSH key pair from a secret to the filesystem.
//!
//! The panel of an "SSH key" secret can export the pair — the private key
//! and, when present, the public key line — to a directory of the user's
//! choice, by default `~/.ssh` (`%USERPROFILE%\.ssh` on Windows). Nothing is
//! written automatically: export is an explicit action, and the private key
//! is decrypted only for the duration of the export. The caller obtains it
//! from [`crate::services::secret_service`] as a `SecretBox`, the same
//! on-demand pattern as a password copy, and lends it to this module.
//!
//! Guarantees:
//!
//! - **No silent overwrite**: a target that already exists is refused
//!   ([`ExportRejection::AlreadyExists`]). Files are created with
//!   `create_new`, which also closes the check/write race. An explicit
//!   overwrite flow would be a separate, confirmed action and is
//!   deliberately not part of this API.
//! - **Symlink refusal**: a symlinked target file or destination directory
//!   is refused ([`ExportRejection::SymlinkRefused`]) so an export cannot be
//!   redirected outside the chosen perimeter. Ancestor directories are not
//!   inspected: standard locations such as `/tmp` are themselves symlinks on
//!   some systems.
//! - **Permissions from creation**: on Unix the private key is created in
//!   `0o600`, the public key in `0o644` and a missing destination directory
//!   in `0o700` — there is no window where the private key sits in a wider
//!   mode. A partial file is removed when a write fails, and the pair is
//!   all-or-nothing: when the public half fails, the private file written by
//!   this call is removed too.
//! - **Windows ACL limitation**: `std` cannot read or set ACLs. Files are
//!   created with default inheritance; inside the user profile that ACL is
//!   restrictive (current user + SYSTEM/Administrators), but a destination
//!   with a permissive ACL can make OpenSSH refuse the key with
//!   `UNPROTECTED PRIVATE KEY FILE`. A dedicated ACL helper is tracked as a
//!   follow-up and the limitation is documented in the user guide.
//!
//! Secret material is only borrowed, never copied, logged or printed: the
//! [`Debug`] implementation of [`SshKeyMaterial`] redacts the private key.
//! Callers must keep the plaintext in `Zeroizing`/`SecretBox` memory and,
//! on a UI thread, run the export on a worker thread (blocking IO).

use std::fmt;
use std::io::Write;
use std::path::{Path, PathBuf};

use thiserror::Error;

#[cfg(unix)]
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};

/// File name used when the secret title yields nothing usable.
pub const FALLBACK_FILE_NAME: &str = "id_ed25519";
/// Longest derived file name, in bytes.
const MAX_FILE_NAME_LEN: usize = 64;
/// Creation mode of the private key (Unix).
pub const PRIVATE_KEY_MODE: u32 = 0o600;
/// Creation mode of the public key (Unix).
pub const PUBLIC_KEY_MODE: u32 = 0o644;
/// Creation mode of a missing destination directory (Unix).
pub const SSH_DIRECTORY_MODE: u32 = 0o700;

/// Why an export was refused by the policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportRejection {
    /// The target file already exists; this API never overwrites.
    AlreadyExists,
    /// The target file or the destination directory is a symlink.
    SymlinkRefused,
    /// The destination path exists but is not a directory.
    NotADirectory,
    /// The file name is empty, a dot path, carries a separator or a control
    /// character, or ends with `.pub` (which would collide with the public
    /// key file name).
    InvalidFileName,
    /// No home directory could be resolved for the default destination.
    HomeDirectoryUnavailable,
}

impl fmt::Display for ExportRejection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AlreadyExists => write!(f, "the target file already exists"),
            Self::SymlinkRefused => write!(f, "the destination is a symlink"),
            Self::NotADirectory => write!(f, "the destination is not a directory"),
            Self::InvalidFileName => write!(f, "the file name is not usable"),
            Self::HomeDirectoryUnavailable => {
                write!(f, "no home directory is available")
            }
        }
    }
}

impl std::error::Error for ExportRejection {}

/// Errors of [`export_keypair`] and [`default_export_dir`].
#[derive(Debug, Error)]
pub enum SshKeyExportError {
    /// The export was refused by the policy.
    #[error("export refused: {0}")]
    Rejected(#[from] ExportRejection),
    /// The file could not be written.
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

/// The key material to export, borrowed from the caller.
///
/// The private key is secret material: the caller keeps it in
/// `Zeroizing`/`SecretBox` memory and the borrow never outlives the export.
pub struct SshKeyMaterial<'a> {
    private_key: &'a str,
    public_key: Option<&'a str>,
}

impl<'a> SshKeyMaterial<'a> {
    /// `private_key` is the OpenSSH private key text; `public_key` is the
    /// optional `.pub` line stored in the secret metadata.
    pub fn new(private_key: &'a str, public_key: Option<&'a str>) -> Self {
        Self {
            private_key,
            public_key,
        }
    }

    /// The private key text. Secret material: keep the borrow scoped.
    pub fn private_key(&self) -> &str {
        self.private_key
    }

    /// The public key line, when the secret carries one.
    pub fn public_key(&self) -> Option<&str> {
        self.public_key
    }
}

impl fmt::Debug for SshKeyMaterial<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("SshKeyMaterial")
            .field("private_key", &"<redacted>")
            .field("public_key", &self.public_key)
            .finish()
    }
}

/// What an export wrote.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportReport {
    /// The destination directory.
    pub directory: PathBuf,
    /// The private key file, created in [`PRIVATE_KEY_MODE`] on Unix.
    pub private_key_path: PathBuf,
    /// The public key file, when the secret carries a public key.
    pub public_key_path: Option<PathBuf>,
}

/// Derives a portable file name from a secret title.
///
/// Runs of characters that are not portable in a file name become a single
/// dash, leading/trailing dashes and dots are trimmed (no hidden file, no
/// dot path), a trailing `.pub` is dropped so the pair keeps unambiguous
/// names, and the result is capped at 64 bytes. When nothing usable remains,
/// [`FALLBACK_FILE_NAME`] is returned. A name the user edits by hand is only
/// safety-checked by [`export_keypair`], not re-sanitized.
pub fn sanitize_file_name(title: &str) -> String {
    let mut name = String::with_capacity(title.len().min(MAX_FILE_NAME_LEN));
    let mut in_separator_run = false;
    for ch in title.trim().chars() {
        let portable = ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.');
        if portable {
            name.push(ch);
            in_separator_run = false;
        } else if !in_separator_run {
            name.push('-');
            in_separator_run = true;
        }
    }
    if name.len() > MAX_FILE_NAME_LEN {
        let mut end = MAX_FILE_NAME_LEN;
        while !name.is_char_boundary(end) {
            end -= 1;
        }
        name.truncate(end);
    }
    // Drop a `.pub` suffix and trim leading/trailing dashes and dots until
    // stable: each changing pass strictly shortens the name. The suffix must
    // go before the dot trim, or a bare ".pub" would lose its dot first and
    // escape the fallback.
    loop {
        let before = name.len();
        if name.ends_with(".pub") {
            name.truncate(name.len() - ".pub".len());
        }
        trim_name_ends(&mut name);
        if name.len() == before {
            break;
        }
    }
    if name.is_empty() {
        name.push_str(FALLBACK_FILE_NAME);
    }
    name
}

/// Trims leading and trailing dashes and dots, which would make the name
/// hidden or turn it into a dot path.
fn trim_name_ends(name: &mut String) {
    let end = name.trim_end_matches(['-', '.']).len();
    name.truncate(end);
    let start = name.len() - name.trim_start_matches(['-', '.']).len();
    if start > 0 {
        name.replace_range(..start, "");
    }
}

/// The default export directory: `~/.ssh`, or `%USERPROFILE%\.ssh` on
/// Windows. The home directory is read from the same environment variables
/// OpenSSH uses for `~`, so no extra dependency is needed.
pub fn default_export_dir() -> Result<PathBuf, SshKeyExportError> {
    let home = home_directory().ok_or(ExportRejection::HomeDirectoryUnavailable)?;
    Ok(ssh_dir_under(&home))
}

#[cfg(windows)]
fn home_directory() -> Option<PathBuf> {
    std::env::var_os("USERPROFILE")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
}

#[cfg(not(windows))]
fn home_directory() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
}

fn ssh_dir_under(home: &Path) -> PathBuf {
    home.join(".ssh")
}

/// Exports the key pair into `directory` under `file_name`.
///
/// The destination directory is created in [`SSH_DIRECTORY_MODE`] when
/// missing (Unix). The private key is written to `<file_name>` and the
/// public key, when present, to `<file_name>.pub`; both get exactly one
/// trailing newline. Existing targets, symlinks and unusable names are
/// refused — see the module documentation for the full policy. The pair is
/// all-or-nothing: a failure on the public half removes the private file
/// this call wrote.
pub fn export_keypair(
    directory: &Path,
    file_name: &str,
    material: &SshKeyMaterial<'_>,
) -> Result<ExportReport, SshKeyExportError> {
    validate_file_name(file_name)?;
    ensure_directory(directory)?;

    let private_key_path = directory.join(file_name);
    let public_key_path = material
        .public_key
        .map(|_| directory.join(format!("{file_name}.pub")));

    refuse_if_unusable(&private_key_path)?;
    if let Some(public_key_path) = &public_key_path {
        refuse_if_unusable(public_key_path)?;
    }

    write_new_file(&private_key_path, material.private_key, PRIVATE_KEY_MODE)?;
    if let (Some(public_key_path), Some(public_key)) = (&public_key_path, material.public_key)
        && let Err(error) = write_new_file(public_key_path, public_key, PUBLIC_KEY_MODE)
    {
        // All-or-nothing: do not leave half a pair behind. The cleanup is
        // best-effort; the original error is what the caller must see.
        let _ = std::fs::remove_file(&private_key_path);
        return Err(error);
    }

    Ok(ExportReport {
        directory: directory.to_path_buf(),
        private_key_path,
        public_key_path,
    })
}

/// Safety-checks a file name the user may have edited by hand.
fn validate_file_name(file_name: &str) -> Result<(), ExportRejection> {
    let invalid = file_name.is_empty()
        || file_name == "."
        || file_name == ".."
        || file_name.contains('/')
        || file_name.contains('\\')
        || file_name.ends_with(".pub")
        || file_name.chars().any(char::is_control);
    if invalid {
        Err(ExportRejection::InvalidFileName)
    } else {
        Ok(())
    }
}

/// Creates the destination directory when missing, and refuses symlinks and
/// non-directories.
fn ensure_directory(directory: &Path) -> Result<(), SshKeyExportError> {
    match std::fs::symlink_metadata(directory) {
        Ok(metadata) => check_directory_metadata(&metadata),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            create_directory(directory)?;
            // Re-check what was actually created (a racing symlink must not
            // slip through between the creation and the first write).
            let metadata = std::fs::symlink_metadata(directory)?;
            check_directory_metadata(&metadata)
        }
        Err(error) => Err(error.into()),
    }
}

fn check_directory_metadata(metadata: &std::fs::Metadata) -> Result<(), SshKeyExportError> {
    if metadata.file_type().is_symlink() {
        return Err(ExportRejection::SymlinkRefused.into());
    }
    if !metadata.is_dir() {
        return Err(ExportRejection::NotADirectory.into());
    }
    Ok(())
}

#[cfg(unix)]
fn create_directory(directory: &Path) -> std::io::Result<()> {
    std::fs::DirBuilder::new()
        .recursive(true)
        .mode(SSH_DIRECTORY_MODE)
        .create(directory)
}

#[cfg(not(unix))]
fn create_directory(directory: &Path) -> std::io::Result<()> {
    // Windows: the directory inherits the ACL of its parent; inside the user
    // profile that inheritance is restrictive. See the module documentation.
    std::fs::create_dir_all(directory)
}

/// Refuses an existing target, with a typed error for symlinks.
///
/// The subsequent `create_new` open closes the race with this check: a
/// symlink swapped in after the check still makes the open fail.
fn refuse_if_unusable(path: &Path) -> Result<(), SshKeyExportError> {
    match std::fs::symlink_metadata(path) {
        Ok(metadata) => {
            if metadata.file_type().is_symlink() {
                Err(ExportRejection::SymlinkRefused.into())
            } else {
                Err(ExportRejection::AlreadyExists.into())
            }
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error.into()),
    }
}

/// Creates `path` exclusively with `mode` from the start (Unix), writes the
/// content with exactly one trailing newline and syncs it. A partial file is
/// removed when the write fails.
fn write_new_file(path: &Path, contents: &str, mode: u32) -> Result<(), SshKeyExportError> {
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    options.mode(mode);
    #[cfg(not(unix))]
    let _ = mode;

    if let Err(error) = write_content(&options, path, contents) {
        let _ = std::fs::remove_file(path);
        return Err(error.into());
    }
    Ok(())
}

fn write_content(
    options: &std::fs::OpenOptions,
    path: &Path,
    contents: &str,
) -> std::io::Result<()> {
    let mut file = options.open(path)?;
    file.write_all(contents.as_bytes())?;
    if !contents.ends_with('\n') {
        file.write_all(b"\n")?;
    }
    file.sync_all()
}

#[cfg(test)]
mod tests {
    use super::*;

    const PRIVATE: &str =
        "-----BEGIN OPENSSH PRIVATE KEY-----\nsynthetic\n-----END OPENSSH PRIVATE KEY-----";
    const PUBLIC: &str = "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIEexample alice@laptop";

    fn material() -> SshKeyMaterial<'static> {
        SshKeyMaterial::new(PRIVATE, Some(PUBLIC))
    }

    #[cfg(unix)]
    fn mode_of(path: &Path) -> std::io::Result<u32> {
        use std::os::unix::fs::PermissionsExt;
        Ok(std::fs::metadata(path)?.permissions().mode() & 0o777)
    }

    #[test]
    fn sanitizes_a_typical_title() {
        assert_eq!(sanitize_file_name("My Server Key"), "My-Server-Key");
        assert_eq!(sanitize_file_name("server/prod\\key"), "server-prod-key");
        assert_eq!(sanitize_file_name("  spaced  "), "spaced");
        assert_eq!(sanitize_file_name("clé SSH"), "cl-SSH");
    }

    #[test]
    fn falls_back_when_the_title_yields_nothing() {
        assert_eq!(sanitize_file_name(""), FALLBACK_FILE_NAME);
        assert_eq!(sanitize_file_name("   "), FALLBACK_FILE_NAME);
        assert_eq!(sanitize_file_name("!!!"), FALLBACK_FILE_NAME);
        assert_eq!(sanitize_file_name("..."), FALLBACK_FILE_NAME);
        assert_eq!(sanitize_file_name(".pub"), FALLBACK_FILE_NAME);
        assert_eq!(sanitize_file_name("-.-"), FALLBACK_FILE_NAME);
    }

    #[test]
    fn trims_dots_and_drops_a_pub_suffix() {
        assert_eq!(sanitize_file_name(".hidden"), "hidden");
        assert_eq!(sanitize_file_name("key.pub"), "key");
        assert_eq!(sanitize_file_name("key.pub."), "key");
        // A bare ".pub." keeps its usable core once the dots are trimmed;
        // what matters is that no derived name ends with ".pub" (the export
        // refuses such names) or is empty.
        assert_eq!(sanitize_file_name(".pub."), "pub");
        assert_eq!(sanitize_file_name("--key--"), "key");
    }

    #[test]
    fn caps_the_derived_name_length() {
        let long = "a".repeat(200);
        let name = sanitize_file_name(&long);
        assert!(name.len() <= MAX_FILE_NAME_LEN);
        assert!(!name.is_empty());
    }

    #[test]
    fn derived_names_always_satisfy_the_export_contract() {
        // Whatever the title, a derived name must be accepted by
        // `validate_file_name`: non-empty, no separator, no dot path and no
        // `.pub` suffix (which the export refuses).
        let long = "x".repeat(100);
        let titles = [
            "",
            ".",
            "..",
            ".pub",
            ".pub.",
            "key.pub",
            "a/b",
            "a\\b",
            "...",
            "-.-",
            "clé SSH",
            "my server",
            long.as_str(),
            ".hidden",
            "a.pub.pub",
        ];
        for title in titles {
            let name = sanitize_file_name(title);
            assert!(
                validate_file_name(&name).is_ok(),
                "derived name {name:?} from {title:?} must be exportable"
            );
        }
    }

    #[test]
    fn resolves_the_default_directory_under_the_home() {
        assert_eq!(
            ssh_dir_under(Path::new("/home/alice")),
            PathBuf::from("/home/alice/.ssh")
        );
        // The environment itself is not mutated in tests: edition 2024 makes
        // `env::set_var` unsafe and the workspace forbids unsafe code.
    }

    #[test]
    fn exports_a_pair_with_permissions_from_creation() -> Result<(), SshKeyExportError> {
        let temp = tempfile::tempdir()?;
        let directory = temp.path().join(".ssh");
        let report = export_keypair(&directory, "id_ed25519", &material())?;

        assert_eq!(report.directory, directory);
        assert_eq!(report.private_key_path, directory.join("id_ed25519"));
        assert_eq!(
            report.public_key_path,
            Some(directory.join("id_ed25519.pub"))
        );
        // Exactly one trailing newline on both files.
        let private = std::fs::read_to_string(&report.private_key_path)?;
        assert_eq!(private, format!("{PRIVATE}\n"));
        let public = std::fs::read_to_string(
            report
                .public_key_path
                .as_ref()
                .ok_or(ExportRejection::InvalidFileName)?,
        )?;
        assert_eq!(public, format!("{PUBLIC}\n"));

        #[cfg(unix)]
        {
            assert_eq!(mode_of(&directory)?, SSH_DIRECTORY_MODE);
            assert_eq!(mode_of(&report.private_key_path)?, PRIVATE_KEY_MODE);
            let public_path = report
                .public_key_path
                .as_ref()
                .ok_or(ExportRejection::InvalidFileName)?;
            assert_eq!(mode_of(public_path)?, PUBLIC_KEY_MODE);
        }
        Ok(())
    }

    #[test]
    fn keeps_an_existing_trailing_newline() -> Result<(), SshKeyExportError> {
        let temp = tempfile::tempdir()?;
        let material = SshKeyMaterial::new("line\n", None);
        let report = export_keypair(temp.path(), "key", &material)?;
        let written = std::fs::read_to_string(&report.private_key_path)?;
        assert_eq!(written, "line\n");
        assert_eq!(report.public_key_path, None);
        Ok(())
    }

    #[test]
    fn refuses_to_overwrite_an_existing_target() -> Result<(), SshKeyExportError> {
        let temp = tempfile::tempdir()?;
        let target = temp.path().join("key");
        std::fs::write(&target, "pre-existing")?;

        assert!(matches!(
            export_keypair(temp.path(), "key", &material()),
            Err(SshKeyExportError::Rejected(ExportRejection::AlreadyExists))
        ));
        // The existing file is untouched and no public half appeared.
        assert_eq!(std::fs::read_to_string(&target)?, "pre-existing");
        assert!(!temp.path().join("key.pub").exists());
        Ok(())
    }

    #[test]
    fn removes_the_private_half_when_the_public_half_fails() -> Result<(), SshKeyExportError> {
        let temp = tempfile::tempdir()?;
        std::fs::write(temp.path().join("key.pub"), "pre-existing")?;

        assert!(matches!(
            export_keypair(temp.path(), "key", &material()),
            Err(SshKeyExportError::Rejected(ExportRejection::AlreadyExists))
        ));
        // All-or-nothing: the private file written by this call is gone.
        assert!(!temp.path().join("key").exists());
        assert_eq!(
            std::fs::read_to_string(temp.path().join("key.pub"))?,
            "pre-existing"
        );
        Ok(())
    }

    #[test]
    fn refuses_unusable_file_names() -> Result<(), SshKeyExportError> {
        let temp = tempfile::tempdir()?;
        for name in ["", ".", "..", "a/b", "a\\b", "key.pub", "bad\u{7f}name"] {
            assert!(
                matches!(
                    export_keypair(temp.path(), name, &material()),
                    Err(SshKeyExportError::Rejected(
                        ExportRejection::InvalidFileName
                    ))
                ),
                "name {name:?} must be refused"
            );
        }
        Ok(())
    }

    #[test]
    fn refuses_a_destination_that_is_not_a_directory() -> Result<(), SshKeyExportError> {
        let temp = tempfile::tempdir()?;
        let file = temp.path().join("not-a-dir");
        std::fs::write(&file, "x")?;
        assert!(matches!(
            export_keypair(&file, "key", &material()),
            Err(SshKeyExportError::Rejected(ExportRejection::NotADirectory))
        ));
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn refuses_a_symlinked_target() -> Result<(), SshKeyExportError> {
        let temp = tempfile::tempdir()?;
        let outside = temp.path().join("outside");
        std::fs::write(&outside, "secret")?;
        std::os::unix::fs::symlink(&outside, temp.path().join("key"))?;

        assert!(matches!(
            export_keypair(temp.path(), "key", &material()),
            Err(SshKeyExportError::Rejected(ExportRejection::SymlinkRefused))
        ));
        assert_eq!(std::fs::read_to_string(&outside)?, "secret");
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn refuses_a_symlinked_destination_directory() -> Result<(), SshKeyExportError> {
        let temp = tempfile::tempdir()?;
        let real = temp.path().join("real");
        std::fs::create_dir(&real)?;
        let link = temp.path().join("link");
        std::os::unix::fs::symlink(&real, &link)?;

        assert!(matches!(
            export_keypair(&link, "key", &material()),
            Err(SshKeyExportError::Rejected(ExportRejection::SymlinkRefused))
        ));
        assert!(!real.join("key").exists());
        Ok(())
    }

    #[test]
    fn debug_never_prints_the_private_key() {
        let debug = format!("{:?}", material());
        assert!(!debug.contains("OPENSSH PRIVATE KEY"));
        assert!(debug.contains("<redacted>"));
    }
}
