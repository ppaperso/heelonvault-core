//! Import of an existing SSH key file into the secret editor.
//!
//! The editor can fill its SSH fields from a file chosen on disk instead of asking the user
//! to paste each part by hand. The content — not the extension — decides what the file is:
//!
//! - a private key (first line `-----BEGIN … PRIVATE KEY-----`, OpenSSH or PEM/PKCS#8), with
//!   an `encrypted` flag when the content mentions `ENCRYPTED` (legacy PEM headers such as
//!   `Proc-Type: 4,ENCRYPTED`, or PKCS#8 `BEGIN ENCRYPTED PRIVATE KEY`), so the UI can invite
//!   the user to fill the passphrase field;
//! - a public key (one line starting with a known algorithm name, the `.pub` format).
//!
//! Anything else is refused. The file is size-capped ([`MAX_KEY_FILE_BYTES`]) and must be
//! valid UTF-8. The content is kept in zeroizing memory: a private key is secret material.
//! The source file is never modified, and neither its content nor its path is logged here.

use std::fmt;
use std::fs::File;
use std::io::Read;
use std::path::Path;

use base64::Engine;
use thiserror::Error;
use zeroize::{Zeroize, Zeroizing};

/// Largest key file accepted (1 MiB): an SSH key is a few hundred bytes.
pub const MAX_KEY_FILE_BYTES: u64 = 1024 * 1024;

/// What a chosen file contains, detected from its content.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyFileKind {
    /// A private key; `encrypted` tells whether it is passphrase-protected.
    PrivateKey {
        /// Whether the content marks the key as passphrase-protected.
        encrypted: bool,
    },
    /// A public key (the `.pub` line).
    PublicKey,
}

/// Why a chosen file was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyFileRejection {
    /// The file is empty.
    Empty,
    /// The file is larger than [`MAX_KEY_FILE_BYTES`].
    TooLarge,
    /// The path does not name a regular file (folder, device, pipe…).
    NotAFile,
    /// The content is not valid UTF-8 text.
    NotUtf8,
    /// The content is neither a recognizable private key nor a public key.
    Unrecognized,
}

impl fmt::Display for KeyFileRejection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "the key file is empty"),
            Self::TooLarge => write!(f, "the key file exceeds the size limit"),
            Self::NotAFile => write!(f, "the path is not a regular file"),
            Self::NotUtf8 => write!(f, "the key file is not valid UTF-8 text"),
            Self::Unrecognized => write!(f, "the content is not a recognizable SSH key"),
        }
    }
}

impl std::error::Error for KeyFileRejection {}

/// Errors of [`read_file`].
#[derive(Debug, Error)]
pub enum KeyFileError {
    /// The file was refused by the import policy.
    #[error("key file rejected: {0}")]
    Rejected(#[from] KeyFileRejection),
    /// The file could not be read.
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

/// A key file read and detected, ready to fill the editor fields.
#[derive(Debug)]
pub struct ImportedKeyFile {
    /// File content; zeroized on drop (a private key is secret material).
    pub content: Zeroizing<String>,
    /// What the content was detected to be.
    pub kind: KeyFileKind,
}

/// One-line public key prefixes (algorithm name followed by the base64 blob).
const PUBLIC_KEY_PREFIXES: &[&str] = &[
    "ssh-ed25519 ",
    "ssh-rsa ",
    "ssh-dss ",
    "ecdsa-sha2-",
    "sk-ecdsa-sha2-",
    "sk-ssh-ed25519@openssh.com ",
];

const OPENSSH_BEGIN: &str = "-----BEGIN OPENSSH PRIVATE KEY-----";
const OPENSSH_END: &str = "-----END OPENSSH PRIVATE KEY-----";
const OPENSSH_MAGIC: &[u8] = b"openssh-key-v1\0";

/// Whether a private key content is passphrase-protected, when determinable.
///
/// OpenSSH containers are parsed: the cipher name sits in the clear header
/// (`none` means unencrypted) — the `ENCRYPTED` marker does not exist in this
/// format. PEM/PKCS#8 keys rely on the `ENCRYPTED` marker in their headers.
/// Returns `None` when the content is not a recognizable private key or the
/// container cannot be parsed.
pub fn encryption_status(content: &str) -> Option<bool> {
    let first_line = content.trim_start().lines().next().unwrap_or_default();
    if first_line == OPENSSH_BEGIN {
        return openssh_ciphername(content).map(|cipher| cipher != "none");
    }
    if first_line.starts_with("-----BEGIN ") && first_line.ends_with("PRIVATE KEY-----") {
        return Some(content.contains("ENCRYPTED"));
    }
    None
}

/// Reads the cipher name from the clear header of an OpenSSH container.
fn openssh_ciphername(content: &str) -> Option<String> {
    let mut b64 = String::new();
    let mut inside = false;
    for line in content.lines() {
        let line = line.trim();
        if line == OPENSSH_BEGIN {
            inside = true;
            continue;
        }
        if line == OPENSSH_END {
            break;
        }
        if inside {
            b64.push_str(line);
        }
    }
    if b64.is_empty() {
        return None;
    }
    let blob = base64::engine::general_purpose::STANDARD.decode(b64).ok()?;
    let magic_len = OPENSSH_MAGIC.len();
    if blob.get(..magic_len)? != OPENSSH_MAGIC {
        return None;
    }
    let len_bytes: [u8; 4] = blob.get(magic_len..magic_len + 4)?.try_into().ok()?;
    let len = usize::try_from(u32::from_be_bytes(len_bytes)).ok()?;
    let name = blob.get(magic_len + 4..magic_len + 4 + len)?;
    std::str::from_utf8(name).ok().map(str::to_string)
}

/// Detects what `content` holds, from the content itself.
pub fn detect_kind(content: &str) -> Option<KeyFileKind> {
    let first_line = content.trim_start().lines().next().unwrap_or_default();
    // The matching END line must be present too: a truncated header alone is not a key.
    if first_line.starts_with("-----BEGIN ")
        && first_line.ends_with("PRIVATE KEY-----")
        && content.contains("-----END ")
    {
        return Some(KeyFileKind::PrivateKey {
            // An unparseable container is reported as unencrypted: the key is
            // broken anyway, and the save checks treat "unknown" as "no block".
            encrypted: encryption_status(content).unwrap_or(false),
        });
    }
    if PUBLIC_KEY_PREFIXES
        .iter()
        .any(|prefix| first_line.starts_with(prefix))
    {
        return Some(KeyFileKind::PublicKey);
    }
    None
}

/// Reads a key file into memory after checking it against the import policy.
///
/// The size is checked before reading and enforced while reading, so a file that grows in the
/// meantime cannot exceed [`MAX_KEY_FILE_BYTES`]; the content must be UTF-8 and recognizable.
pub fn read_file(path: &Path) -> Result<ImportedKeyFile, KeyFileError> {
    let metadata = std::fs::metadata(path)?;
    if !metadata.is_file() {
        return Err(KeyFileRejection::NotAFile.into());
    }
    let size = metadata.len();
    if size > MAX_KEY_FILE_BYTES {
        return Err(KeyFileRejection::TooLarge.into());
    }
    if size == 0 {
        return Err(KeyFileRejection::Empty.into());
    }
    let file = File::open(path)?;
    let capacity = usize::try_from(size).map_err(|_| KeyFileRejection::TooLarge)?;
    // Sized up front so the buffer is not reallocated (and copied) while reading; a partial
    // read is wiped when the guard drops on error.
    let mut buffer = Zeroizing::new(Vec::with_capacity(capacity.saturating_add(1)));
    file.take(MAX_KEY_FILE_BYTES + 1).read_to_end(&mut buffer)?;
    if u64::try_from(buffer.len()).map_err(|_| KeyFileRejection::TooLarge)? > MAX_KEY_FILE_BYTES {
        return Err(KeyFileRejection::TooLarge.into());
    }
    if buffer.is_empty() {
        return Err(KeyFileRejection::Empty.into());
    }
    let content = match String::from_utf8(std::mem::take(&mut *buffer)) {
        Ok(text) => Zeroizing::new(text),
        Err(error) => {
            // Wipe the bytes before dropping the error.
            let mut bytes = error.into_bytes();
            bytes.zeroize();
            return Err(KeyFileRejection::NotUtf8.into());
        }
    };
    let kind = detect_kind(content.as_str()).ok_or(KeyFileRejection::Unrecognized)?;
    Ok(ImportedKeyFile { content, kind })
}

/// Reads the public key file that conventionally sits next to a private key:
/// the same file name with `.pub` appended (`id_ed25519` → `id_ed25519.pub`,
/// the `ssh-keygen` convention), in the same folder.
///
/// Only that exact sibling is looked up, never another `.pub` of the folder: a
/// neighbouring file could belong to a different key. The content must be a
/// recognizable public key line. Returns `None` when the sibling is missing,
/// unreadable, too large or not a public key. A public key is not secret; the
/// content is returned trimmed of its trailing newline.
pub fn read_sibling_public_key(private_key_path: &Path) -> Option<String> {
    let mut file_name = private_key_path.file_name()?.to_os_string();
    file_name.push(".pub");
    let public_path = private_key_path.with_file_name(file_name);
    let size = std::fs::metadata(&public_path).ok()?.len();
    if size > MAX_KEY_FILE_BYTES {
        return None;
    }
    let content = std::fs::read_to_string(&public_path).ok()?;
    let trimmed = content.trim();
    (detect_kind(trimmed) == Some(KeyFileKind::PublicKey)).then(|| trimmed.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    // Well-formed minimal OpenSSH container (cipher "none"), built for these
    // tests; it protects nothing.
    const OPENSSH_PRIVATE: &str = "-----BEGIN OPENSSH PRIVATE KEY-----\nb3BlbnNzaC1rZXktdjEAAAAABG5vbmUAAAAEbm9uZQAAAAAAAAABAAAAA3B1YgAAAAA=\n-----END OPENSSH PRIVATE KEY-----\n";
    // Throwaway OpenSSH container encrypted with aes256-ctr, generated with
    // ssh-keygen for these tests only; it protects nothing.
    const OPENSSH_ENCRYPTED_PRIVATE: &str = "-----BEGIN OPENSSH PRIVATE KEY-----\nb3BlbnNzaC1rZXktdjEAAAAACmFlczI1Ni1jdHIAAAAGYmNyeXB0AAAAGAAAABANXWRav5\nwtJaqv/VkLQyTTAAAAIAAAAAEAAAAzAAAAC3NzaC1lZDI1NTE5AAAAIBbsgxQrEvNeDidN\naZAaV+zOL50nM9o6UaFrJHMNWMNzAAAAoAuAia8K67mIrZmYoKR2EWpfCkxZJ6+5RrqJa7\nyra+ktDM2I+7ZqmdLU05bQccSE8sRte9zldgavqtGHBLVGBU2KgL8S1G1oQ42LBukte0sa\nFUK3Ywxq1UW7id2jFNGIrx7bYYisCv0h0Qf3MHb7z6vbVnf3dHalIvcMzrWgNxtHPPIft9\n74IVSSWFlSYcSistxVBbey4/AbegnW/rVNV+M=\n-----END OPENSSH PRIVATE KEY-----\n";
    const PEM_ENCRYPTED_PRIVATE: &str = "-----BEGIN RSA PRIVATE KEY-----\nProc-Type: 4,ENCRYPTED\nDEK-Info: AES-128-CBC,0123456789ABCDEF\n\nsynthetic\n-----END RSA PRIVATE KEY-----\n";
    const PKCS8_ENCRYPTED_PRIVATE: &str =
        "-----BEGIN ENCRYPTED PRIVATE KEY-----\nsynthetic\n-----END ENCRYPTED PRIVATE KEY-----\n";
    const PKCS8_PRIVATE: &str =
        "-----BEGIN PRIVATE KEY-----\nsynthetic\n-----END PRIVATE KEY-----\n";
    const ED25519_PUBLIC: &str = "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAISynthetic user@host\n";
    const RSA_PUBLIC: &str = "ssh-rsa AAAAB3NzaC1yc2EAAAADAQABAAABgQCSynthetic user@host\n";
    const ECDSA_PUBLIC: &str = "ecdsa-sha2-nistp256 AAAAE2VjZHNhLXNoYTItbmlzdHAyNTw= user@host\n";

    #[test]
    fn detects_private_keys() {
        assert_eq!(
            detect_kind(OPENSSH_PRIVATE),
            Some(KeyFileKind::PrivateKey { encrypted: false })
        );
        // OpenSSH encryption is parsed from the container, not marker-based.
        assert_eq!(
            detect_kind(OPENSSH_ENCRYPTED_PRIVATE),
            Some(KeyFileKind::PrivateKey { encrypted: true })
        );
        assert_eq!(
            detect_kind(PEM_ENCRYPTED_PRIVATE),
            Some(KeyFileKind::PrivateKey { encrypted: true })
        );
        assert_eq!(
            detect_kind(PKCS8_ENCRYPTED_PRIVATE),
            Some(KeyFileKind::PrivateKey { encrypted: true })
        );
        assert_eq!(
            detect_kind(PKCS8_PRIVATE),
            Some(KeyFileKind::PrivateKey { encrypted: false })
        );
        // Leading whitespace does not hide the header.
        assert_eq!(
            detect_kind(&format!("\n  {OPENSSH_PRIVATE}")),
            Some(KeyFileKind::PrivateKey { encrypted: false })
        );
    }

    #[test]
    fn detects_encryption_status() {
        assert_eq!(encryption_status(OPENSSH_PRIVATE), Some(false));
        assert_eq!(encryption_status(OPENSSH_ENCRYPTED_PRIVATE), Some(true));
        assert_eq!(encryption_status(PEM_ENCRYPTED_PRIVATE), Some(true));
        assert_eq!(encryption_status(PKCS8_ENCRYPTED_PRIVATE), Some(true));
        assert_eq!(encryption_status(PKCS8_PRIVATE), Some(false));
        // Not private keys, or unparseable containers: undeterminable.
        assert_eq!(encryption_status(ED25519_PUBLIC), None);
        assert_eq!(encryption_status("hello world\n"), None);
        assert_eq!(
            encryption_status(
                "-----BEGIN OPENSSH PRIVATE KEY-----\n!!!\n-----END OPENSSH PRIVATE KEY-----"
            ),
            None
        );
    }

    #[test]
    fn detects_public_keys() {
        assert_eq!(detect_kind(ED25519_PUBLIC), Some(KeyFileKind::PublicKey));
        assert_eq!(detect_kind(RSA_PUBLIC), Some(KeyFileKind::PublicKey));
        assert_eq!(detect_kind(ECDSA_PUBLIC), Some(KeyFileKind::PublicKey));
    }

    #[test]
    fn refuses_unrecognizable_content() {
        assert_eq!(detect_kind(""), None);
        assert_eq!(detect_kind("hello world\n"), None);
        assert_eq!(
            detect_kind("-----BEGIN CERTIFICATE-----\nsynthetic\n"),
            None
        );
        // A private key header that is not closed on the first line is not a key file.
        assert_eq!(detect_kind("-----BEGIN OPENSSH PRIVATE KEY-----"), None);
    }

    #[test]
    fn reads_a_private_key_file() -> Result<(), Box<dyn std::error::Error>> {
        let dir = std::env::temp_dir().join(format!("heelonvault-key-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&dir)?;
        let path = dir.join("id_ed25519");
        std::fs::write(&path, OPENSSH_PRIVATE)?;
        let imported = read_file(&path)?;
        assert_eq!(imported.kind, KeyFileKind::PrivateKey { encrypted: false });
        assert_eq!(imported.content.as_str(), OPENSSH_PRIVATE);
        std::fs::remove_dir_all(&dir)?;
        Ok(())
    }

    #[test]
    fn reads_a_public_key_file() -> Result<(), Box<dyn std::error::Error>> {
        let dir = std::env::temp_dir().join(format!("heelonvault-key-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&dir)?;
        let path = dir.join("id_ed25519.pub");
        std::fs::write(&path, ED25519_PUBLIC)?;
        let imported = read_file(&path)?;
        assert_eq!(imported.kind, KeyFileKind::PublicKey);
        assert_eq!(imported.content.as_str(), ED25519_PUBLIC);
        std::fs::remove_dir_all(&dir)?;
        Ok(())
    }

    #[test]
    fn finds_the_sibling_public_key() -> Result<(), Box<dyn std::error::Error>> {
        let dir = std::env::temp_dir().join(format!("heelonvault-key-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&dir)?;
        let private = dir.join("id_ed25519");
        std::fs::write(&private, OPENSSH_PRIVATE)?;

        // The conventional sibling is picked up, trimmed of its trailing newline.
        std::fs::write(dir.join("id_ed25519.pub"), ED25519_PUBLIC)?;
        assert_eq!(
            read_sibling_public_key(&private).as_deref(),
            Some(ED25519_PUBLIC.trim())
        );

        // A .pub with another name is not picked up: it could be another key's.
        std::fs::remove_file(dir.join("id_ed25519.pub"))?;
        std::fs::write(dir.join("other.pub"), ED25519_PUBLIC)?;
        assert_eq!(read_sibling_public_key(&private), None);

        // A sibling that is not a public key is refused.
        std::fs::write(dir.join("id_ed25519.pub"), "not a key\n")?;
        assert_eq!(read_sibling_public_key(&private), None);

        // A sibling holding a private key is refused too.
        std::fs::write(dir.join("id_ed25519.pub"), OPENSSH_PRIVATE)?;
        assert_eq!(read_sibling_public_key(&private), None);

        // No sibling at all.
        std::fs::remove_file(dir.join("id_ed25519.pub"))?;
        assert_eq!(read_sibling_public_key(&private), None);

        std::fs::remove_dir_all(&dir)?;
        Ok(())
    }

    #[test]
    fn refuses_invalid_files() -> Result<(), Box<dyn std::error::Error>> {
        let dir = std::env::temp_dir().join(format!("heelonvault-key-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&dir)?;

        let empty = dir.join("empty");
        std::fs::write(&empty, b"")?;
        assert!(matches!(
            read_file(&empty),
            Err(KeyFileError::Rejected(KeyFileRejection::Empty))
        ));

        let binary = dir.join("binary");
        std::fs::write(&binary, [0xFF, 0xFE, 0x00])?;
        assert!(matches!(
            read_file(&binary),
            Err(KeyFileError::Rejected(KeyFileRejection::NotUtf8))
        ));

        let garbage = dir.join("notes.txt");
        std::fs::write(&garbage, "not a key\n")?;
        assert!(matches!(
            read_file(&garbage),
            Err(KeyFileError::Rejected(KeyFileRejection::Unrecognized))
        ));

        assert!(matches!(
            read_file(&dir),
            Err(KeyFileError::Rejected(KeyFileRejection::NotAFile))
        ));

        let huge = dir.join("huge");
        let file = std::fs::File::create(&huge)?;
        file.set_len(MAX_KEY_FILE_BYTES + 1)?;
        assert!(matches!(
            read_file(&huge),
            Err(KeyFileError::Rejected(KeyFileRejection::TooLarge))
        ));

        std::fs::remove_dir_all(&dir)?;
        Ok(())
    }
}
