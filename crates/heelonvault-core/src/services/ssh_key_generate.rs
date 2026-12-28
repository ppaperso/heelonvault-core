//! Generation of SSH key pairs from scratch.
//!
//! The editor can create an ed25519 key pair instead of importing an existing
//! file. The private key is exported in the OpenSSH `openssh-key-v1` container:
//! in clear when no passphrase is given, encrypted with bcrypt + AES-256-CTR
//! when one is — the format `ssh-keygen` writes and [`ssh_key_verify`] reads.
//! The public key line keeps its optional comment; the caller stores it as-is
//! in `metadata_json.ssh_public_key`.
//!
//! The generated pair is re-checked with [`ssh_key_verify::check_passphrase`]
//! before it is returned, so a passphrase stored next to the key always
//! decrypts it. Secret material stays in [`Zeroizing`] memory and is never
//! printed: the `Debug` of [`GeneratedKeyPair`] redacts the private key, and
//! nothing here logs key material or passphrases.
//!
//! Generation is CPU-heavy (the bcrypt KDF when a passphrase is given):
//! callers on a UI thread must run it on a worker thread.

use getrandom::SysRng;
use getrandom::rand_core::UnwrapErr;
use ssh_key::{Algorithm, LineEnding, PrivateKey};
use zeroize::Zeroizing;

use crate::errors::AppError;
use crate::services::ssh_key_verify::{self, PassphraseCheck};

/// Algorithm of a generated SSH key.
///
/// `#[non_exhaustive]` so ecdsa/rsa can be added later without breaking
/// downstream matches.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum SshKeyAlgorithm {
    /// ed25519: small, fast, the modern default.
    Ed25519,
}

/// A freshly generated SSH key pair.
pub struct GeneratedKeyPair {
    /// Private key in OpenSSH format, encrypted when a passphrase was given.
    private_key: Zeroizing<String>,
    /// Public key line: `ssh-ed25519 <base64> [comment]`.
    public_key: String,
}

impl GeneratedKeyPair {
    /// The private key in OpenSSH format. Secret material: keep the borrow
    /// scoped; the `Zeroizing` wipes it on drop.
    pub fn private_key(&self) -> &Zeroizing<String> {
        &self.private_key
    }

    /// The public key line. Not secret: it is meant to be distributed.
    pub fn public_key(&self) -> &str {
        &self.public_key
    }
}

impl std::fmt::Debug for GeneratedKeyPair {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("GeneratedKeyPair")
            .field("private_key", &"<redacted>")
            .field("public_key", &self.public_key)
            .finish()
    }
}

/// Generates a key pair for `algorithm`. An absent or empty `passphrase`
/// exports the private key in clear; otherwise the export is encrypted with
/// that passphrase. `comment` is appended to the public key line when given.
///
/// The pair is verified with [`ssh_key_verify::check_passphrase`] before being
/// returned: a generated key that its own passphrase does not open is an
/// internal error, never a key handed to the user.
pub fn generate_keypair(
    algorithm: SshKeyAlgorithm,
    passphrase: Option<&str>,
    comment: Option<&str>,
) -> Result<GeneratedKeyPair, AppError> {
    let algorithm = match algorithm {
        SshKeyAlgorithm::Ed25519 => Algorithm::Ed25519,
    };
    let passphrase = passphrase.filter(|passphrase| !passphrase.is_empty());
    // System RNG; `UnwrapErr` adapts it to the infallible `CryptoRng` that
    // `PrivateKey::random` requires (a failed OS RNG is fatal anyway).
    let mut rng = UnwrapErr(SysRng);
    let mut private_key = PrivateKey::random(&mut rng, algorithm)
        .map_err(|err| AppError::Crypto(format!("ssh key generation failed: {err}")))?;
    if let Some(comment) = comment {
        // Embedded in the private section, like `ssh-keygen` writes it.
        private_key.set_comment(comment);
    }
    let mut private_key = match passphrase {
        Some(passphrase) => private_key
            .encrypt(&mut rng, passphrase)
            .map_err(|err| AppError::Crypto(format!("ssh key encryption failed: {err}")))?,
        None => private_key,
    };
    if let Some(comment) = comment {
        // `encrypt` rebuilds the public key from its key data only and drops the
        // comment: re-apply it so the public line carries it too.
        private_key.set_comment(comment);
    }
    let private_pem = private_key
        .to_openssh(LineEnding::LF)
        .map_err(|err| AppError::Crypto(format!("ssh key encoding failed: {err}")))?;
    let public_key = private_key
        .public_key()
        .to_openssh()
        .map_err(|err| AppError::Crypto(format!("ssh public key encoding failed: {err}")))?;

    // Auto-verification: what we wrote must open with what we will store.
    let check = ssh_key_verify::check_passphrase(&private_pem, passphrase.unwrap_or(""));
    let expected = if passphrase.is_some() {
        PassphraseCheck::Verified
    } else {
        PassphraseCheck::NotEncrypted
    };
    if check != expected {
        return Err(AppError::Crypto(format!(
            "generated ssh key failed its own verification: {check:?}"
        )));
    }

    Ok(GeneratedKeyPair {
        private_key: private_pem,
        public_key,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const PASSPHRASE: &str = "correct horse battery staple";

    #[test]
    fn generates_an_unencrypted_parsable_key() -> Result<(), AppError> {
        let pair = generate_keypair(SshKeyAlgorithm::Ed25519, None, None)?;
        let private = pair.private_key();
        assert!(private.starts_with("-----BEGIN OPENSSH PRIVATE KEY-----"));
        assert!(private.ends_with("-----END OPENSSH PRIVATE KEY-----\n"));
        assert_eq!(
            ssh_key_verify::check_passphrase(private, "anything"),
            PassphraseCheck::NotEncrypted
        );
        assert!(pair.public_key().starts_with("ssh-ed25519 "));
        Ok(())
    }

    #[test]
    fn generates_an_encrypted_key_that_its_passphrase_opens() -> Result<(), AppError> {
        let pair = generate_keypair(SshKeyAlgorithm::Ed25519, Some(PASSPHRASE), None)?;
        assert_eq!(
            ssh_key_verify::check_passphrase(pair.private_key(), PASSPHRASE),
            PassphraseCheck::Verified
        );
        Ok(())
    }

    #[test]
    fn refuses_a_wrong_passphrase_on_the_generated_key() -> Result<(), AppError> {
        let pair = generate_keypair(SshKeyAlgorithm::Ed25519, Some(PASSPHRASE), None)?;
        assert_eq!(
            ssh_key_verify::check_passphrase(pair.private_key(), "wrong passphrase"),
            PassphraseCheck::Mismatch
        );
        Ok(())
    }

    #[test]
    fn generated_keys_are_unique() -> Result<(), AppError> {
        let first = generate_keypair(SshKeyAlgorithm::Ed25519, None, None)?;
        let second = generate_keypair(SshKeyAlgorithm::Ed25519, None, None)?;
        assert_ne!(first.private_key().as_str(), second.private_key().as_str());
        assert_ne!(first.public_key(), second.public_key());
        Ok(())
    }

    #[test]
    fn keeps_the_comment_on_the_public_line() -> Result<(), AppError> {
        let pair = generate_keypair(SshKeyAlgorithm::Ed25519, None, Some("alice@laptop"))?;
        assert!(pair.public_key().ends_with(" alice@laptop"));
        // A single line, so it stays importable as a `.pub` file.
        assert_eq!(pair.public_key().lines().count(), 1);
        Ok(())
    }

    #[test]
    fn keeps_the_comment_when_the_key_is_encrypted() -> Result<(), AppError> {
        // `encrypt` rebuilds the public key from its key data: the comment must
        // be re-applied after it, or the public line loses it.
        let pair = generate_keypair(
            SshKeyAlgorithm::Ed25519,
            Some(PASSPHRASE),
            Some("alice@laptop"),
        )?;
        assert!(pair.public_key().ends_with(" alice@laptop"));
        assert_eq!(
            ssh_key_verify::check_passphrase(pair.private_key(), PASSPHRASE),
            PassphraseCheck::Verified
        );
        Ok(())
    }

    #[test]
    fn treats_an_empty_passphrase_as_absent() -> Result<(), AppError> {
        let pair = generate_keypair(SshKeyAlgorithm::Ed25519, Some(""), None)?;
        assert_eq!(
            ssh_key_verify::check_passphrase(pair.private_key(), ""),
            PassphraseCheck::NotEncrypted
        );
        Ok(())
    }

    #[test]
    fn debug_never_prints_the_private_key() -> Result<(), AppError> {
        let pair = generate_keypair(SshKeyAlgorithm::Ed25519, Some(PASSPHRASE), None)?;
        let debug = format!("{pair:?}");
        assert!(!debug.contains("PRIVATE KEY"));
        assert!(debug.contains("<redacted>"));
        Ok(())
    }
}
