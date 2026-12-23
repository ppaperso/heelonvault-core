//! Passphrase verification for OpenSSH private keys.
//!
//! Importing an encrypted key must not accept a passphrase that does not
//! decrypt it. This module parses the `openssh-key-v1` container (the format
//! `ssh-keygen` writes), derives the encryption key with bcrypt_pbkdf,
//! decrypts the private section with AES-CTR or AES-CBC and compares the
//! checkints: two uint32 that are only equal when the passphrase is right.
//!
//! The parse is algorithm-agnostic — ed25519, rsa, ecdsa… all live inside the
//! encrypted section, so every key type is covered uniformly. Formats this
//! module does not support (PEM, PKCS#8, exotic ciphers or KDFs) report
//! [`PassphraseCheck::Unsupported`] so the caller can allow the save instead
//! of blocking a key that worked before. Decrypted buffers are zeroized: they
//! hold the plaintext private key. Nothing here logs key material or
//! passphrases.

use std::fmt;

use base64::Engine;
use zeroize::Zeroizing;

use crate::errors::AppError;
use crate::services::ssh_key_file::encryption_status;
use crate::services::ssh_passphrase::PassphraseChange;

/// Result of checking a passphrase against a private key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PassphraseCheck {
    /// The key is not encrypted: no passphrase applies.
    NotEncrypted,
    /// The passphrase decrypts the key (checkints match).
    Verified,
    /// The passphrase does not decrypt the key.
    Mismatch,
    /// The format, cipher or KDF is not supported by the verifier.
    Unsupported,
    /// The content claims to be an OpenSSH key but cannot be parsed.
    Malformed,
}

/// Why a save was refused because of the SSH key passphrase.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SshKeyRejection {
    /// The entered passphrase does not decrypt the key.
    PassphraseMismatch,
    /// A passphrase was entered for a key that is not encrypted.
    PassphraseNotNeeded,
    /// The key is encrypted but no passphrase would be stored.
    PassphraseRequired,
}

impl fmt::Display for SshKeyRejection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PassphraseMismatch => write!(f, "the passphrase does not decrypt the key"),
            Self::PassphraseNotNeeded => write!(f, "the key is not encrypted"),
            Self::PassphraseRequired => write!(f, "the key is encrypted but no passphrase is set"),
        }
    }
}

impl std::error::Error for SshKeyRejection {}

/// Highest bcrypt rounds accepted: beyond this the derivation would burn CPU
/// on a hostile file instead of checking a passphrase.
const MAX_KDF_ROUNDS: u32 = 1024;

const OPENSSH_MAGIC: &[u8] = b"openssh-key-v1\0";
const BEGIN_HEADER: &str = "-----BEGIN OPENSSH PRIVATE KEY-----";
const END_HEADER: &str = "-----END OPENSSH PRIVATE KEY-----";

/// Checks `passphrase` against the OpenSSH private key `content`.
pub fn check_passphrase(content: &str, passphrase: &str) -> PassphraseCheck {
    if !content.contains(BEGIN_HEADER) {
        // PEM, PKCS#8, public keys, anything else: not verifiable here.
        return PassphraseCheck::Unsupported;
    }
    let Some(blob) = decode_base64_section(content) else {
        return PassphraseCheck::Malformed;
    };
    let mut reader = Reader::new(&blob);
    if reader.take(OPENSSH_MAGIC.len()) != Some(OPENSSH_MAGIC) {
        return PassphraseCheck::Malformed;
    }
    let (Some(ciphername), Some(kdfname), Some(kdfoptions)) =
        (reader.string(), reader.string(), reader.string())
    else {
        return PassphraseCheck::Malformed;
    };
    // nkeys and the public key blob are not needed for the check.
    if reader.u32().is_none() || reader.string().is_none() {
        return PassphraseCheck::Malformed;
    }
    let Some(encrypted) = reader.string() else {
        return PassphraseCheck::Malformed;
    };
    let Ok(ciphername) = std::str::from_utf8(ciphername) else {
        return PassphraseCheck::Malformed;
    };
    if ciphername == "none" {
        return PassphraseCheck::NotEncrypted;
    }
    if kdfname != b"bcrypt" {
        return PassphraseCheck::Unsupported;
    }
    let mut kdf = Reader::new(kdfoptions);
    let (Some(salt), Some(rounds)) = (kdf.string(), kdf.u32()) else {
        return PassphraseCheck::Malformed;
    };
    if rounds == 0 || rounds > MAX_KDF_ROUNDS {
        return PassphraseCheck::Unsupported;
    }
    let Some((key_len, mode)) = cipher_params(ciphername) else {
        return PassphraseCheck::Unsupported;
    };
    // OpenSSH never encrypts a key with an empty passphrase, and bcrypt
    // refuses one: an empty passphrase simply does not decrypt the key.
    if passphrase.is_empty() {
        return PassphraseCheck::Mismatch;
    }
    if salt.is_empty() {
        return PassphraseCheck::Malformed;
    }
    let mut derived = Zeroizing::new(vec![0u8; key_len + 16]);
    if bcrypt_pbkdf::bcrypt_pbkdf(passphrase.as_bytes(), salt, rounds, &mut derived[..]).is_err() {
        return PassphraseCheck::Malformed;
    }
    let (key, iv) = derived.split_at(key_len);
    let mut section = Zeroizing::new(encrypted.to_vec());
    let decrypted = match mode {
        Mode::Ctr => ctr_decrypt(ciphername, key, iv, &mut section),
        Mode::Cbc => cbc_decrypt(ciphername, key, iv, &mut section),
    };
    if !decrypted || section.len() < 8 {
        return PassphraseCheck::Malformed;
    }
    if section[0..4] == section[4..8] {
        PassphraseCheck::Verified
    } else {
        PassphraseCheck::Mismatch
    }
}

/// Checks a new or changed key content before a save.
///
/// An entered passphrase ([`PassphraseChange::Set`]) is verified against the
/// key. When no passphrase would apply to this key — empty field, explicit
/// clear, or a kept passphrase that belongs to the previous key — an
/// encrypted key is refused: saving it would store an unusable secret.
/// Formats the verifier does not support are allowed through: the check must
/// never block a key that saved fine before.
pub fn check_new_key_save(
    key_text: &str,
    change: &Option<PassphraseChange>,
) -> Result<(), AppError> {
    match change {
        Some(PassphraseChange::Set(passphrase)) if !passphrase.is_empty() => {
            verify_entered_passphrase(key_text, passphrase.as_str())
        }
        _ => require_passphrase_for_encrypted(key_text),
    }
}

/// Checks a passphrase change against the stored key of an edited secret
/// whose key content is unchanged (the editor does not hold it).
///
/// An entered passphrase is verified against the stored key; removing it
/// (emptied or cleared) is refused when the stored key is encrypted. A kept
/// passphrase is left untouched. When the stored key is unavailable, nothing
/// can be checked and the save proceeds.
pub fn check_stored_key_save(
    key_text: Option<&str>,
    change: &Option<PassphraseChange>,
) -> Result<(), AppError> {
    let Some(key_text) = key_text else {
        return Ok(());
    };
    match change {
        Some(PassphraseChange::Set(passphrase)) if !passphrase.is_empty() => {
            verify_entered_passphrase(key_text, passphrase.as_str())
        }
        Some(PassphraseChange::Set(_)) | Some(PassphraseChange::Clear) => {
            require_passphrase_for_encrypted(key_text)
        }
        _ => Ok(()),
    }
}

/// Verifies an entered passphrase against a key content.
fn verify_entered_passphrase(key_text: &str, passphrase: &str) -> Result<(), AppError> {
    match check_passphrase(key_text, passphrase) {
        PassphraseCheck::Mismatch => Err(AppError::SshKeyRejected(
            SshKeyRejection::PassphraseMismatch,
        )),
        PassphraseCheck::NotEncrypted => Err(AppError::SshKeyRejected(
            SshKeyRejection::PassphraseNotNeeded,
        )),
        PassphraseCheck::Verified | PassphraseCheck::Unsupported | PassphraseCheck::Malformed => {
            Ok(())
        }
    }
}

/// Refuses to save an encrypted key that would end up without a passphrase.
fn require_passphrase_for_encrypted(key_text: &str) -> Result<(), AppError> {
    if encryption_status(key_text) == Some(true) {
        return Err(AppError::SshKeyRejected(
            SshKeyRejection::PassphraseRequired,
        ));
    }
    Ok(())
}

enum Mode {
    Ctr,
    Cbc,
}

/// Key length in bytes and mode for a supported cipher name.
fn cipher_params(name: &str) -> Option<(usize, Mode)> {
    match name {
        "aes128-ctr" => Some((16, Mode::Ctr)),
        "aes192-ctr" => Some((24, Mode::Ctr)),
        "aes256-ctr" => Some((32, Mode::Ctr)),
        "aes128-cbc" => Some((16, Mode::Cbc)),
        "aes192-cbc" => Some((24, Mode::Cbc)),
        "aes256-cbc" => Some((32, Mode::Cbc)),
        _ => None,
    }
}

/// Decrypts in place with AES-CTR (big-endian counter, as OpenSSH uses).
fn ctr_decrypt(name: &str, key: &[u8], iv: &[u8], buf: &mut [u8]) -> bool {
    use ctr::cipher::{KeyIvInit, StreamCipher};
    macro_rules! run {
        ($aes:ty) => {{
            let Ok(mut cipher) = ctr::Ctr128BE::<$aes>::new_from_slices(key, iv) else {
                return false;
            };
            cipher.apply_keystream(buf);
            true
        }};
    }
    match name {
        "aes128-ctr" => run!(aes::Aes128),
        "aes192-ctr" => run!(aes::Aes192),
        "aes256-ctr" => run!(aes::Aes256),
        _ => false,
    }
}

/// Decrypts in place with AES-CBC, chaining the blocks over the previous
/// ciphertext block (the IV for the first one).
fn cbc_decrypt(name: &str, key: &[u8], iv: &[u8], buf: &mut [u8]) -> bool {
    use aes::cipher::{Array, BlockCipherDecrypt, KeyInit};
    if iv.len() != 16 || !buf.len().is_multiple_of(16) {
        return false;
    }
    macro_rules! run {
        ($aes:ty) => {{
            let Ok(cipher) = <$aes>::new_from_slice(key) else {
                return false;
            };
            let mut prev = [0u8; 16];
            prev.copy_from_slice(iv);
            for chunk in buf.chunks_exact_mut(16) {
                let mut saved = [0u8; 16];
                saved.copy_from_slice(chunk);
                let mut block = Array::from(saved);
                cipher.decrypt_block(&mut block);
                for (index, byte) in chunk.iter_mut().enumerate() {
                    *byte = block[index] ^ prev[index];
                }
                prev = saved;
            }
            true
        }};
    }
    match name {
        "aes128-cbc" => run!(aes::Aes128),
        "aes192-cbc" => run!(aes::Aes192),
        "aes256-cbc" => run!(aes::Aes256),
        _ => false,
    }
}

/// Decodes the base64 section between the OpenSSH header lines.
fn decode_base64_section(content: &str) -> Option<Vec<u8>> {
    let mut b64 = String::new();
    let mut inside = false;
    for line in content.lines() {
        let line = line.trim();
        if line == BEGIN_HEADER {
            inside = true;
            continue;
        }
        if line == END_HEADER {
            break;
        }
        if inside {
            b64.push_str(line);
        }
    }
    if b64.is_empty() {
        return None;
    }
    base64::engine::general_purpose::STANDARD.decode(b64).ok()
}

/// Big-endian reader over the binary container.
struct Reader<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }

    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let end = self.pos.checked_add(n)?;
        let slice = self.buf.get(self.pos..end)?;
        self.pos = end;
        Some(slice)
    }

    fn u32(&mut self) -> Option<u32> {
        let bytes = self.take(4)?;
        Some(u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    }

    fn string(&mut self) -> Option<&'a [u8]> {
        let len = usize::try_from(self.u32()?).ok()?;
        self.take(len)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Throwaway vectors generated with ssh-keygen for these tests only;
    // they protect nothing and are not real secrets.
    const PLAIN_KEY: &str = "-----BEGIN OPENSSH PRIVATE KEY-----\nb3BlbnNzaC1rZXktdjEAAAAABG5vbmUAAAAEbm9uZQAAAAAAAAABAAAAMwAAAAtzc2gtZW\nQyNTUxOQAAACCRay+KEgwa9V8JpRamKUds3IVCKKhc3n1uLgFSa8E0+QAAAJjmVQ7z5lUO\n8wAAAAtzc2gtZWQyNTUxOQAAACCRay+KEgwa9V8JpRamKUds3IVCKKhc3n1uLgFSa8E0+Q\nAAAEB6M7LHhXvwE2jOqYDRdNU8njZOyhE51IkVaEXodsdmnZFrL4oSDBr1XwmlFqYpR2zc\nhUIoqFzefW4uAVJrwTT5AAAADmh2LXRlc3QtdmVjdG9yAQIDBAUGBw==\n-----END OPENSSH PRIVATE KEY-----\n";
    const ENC_KEY: &str = "-----BEGIN OPENSSH PRIVATE KEY-----\nb3BlbnNzaC1rZXktdjEAAAAACmFlczI1Ni1jdHIAAAAGYmNyeXB0AAAAGAAAABANXWRav5\nwtJaqv/VkLQyTTAAAAIAAAAAEAAAAzAAAAC3NzaC1lZDI1NTE5AAAAIBbsgxQrEvNeDidN\naZAaV+zOL50nM9o6UaFrJHMNWMNzAAAAoAuAia8K67mIrZmYoKR2EWpfCkxZJ6+5RrqJa7\nyra+ktDM2I+7ZqmdLU05bQccSE8sRte9zldgavqtGHBLVGBU2KgL8S1G1oQ42LBukte0sa\nFUK3Ywxq1UW7id2jFNGIrx7bYYisCv0h0Qf3MHb7z6vbVnf3dHalIvcMzrWgNxtHPPIft9\n74IVSSWFlSYcSistxVBbey4/AbegnW/rVNV+M=\n-----END OPENSSH PRIVATE KEY-----\n";
    const ENC_PASSPHRASE: &str = "correct horse battery";
    const CBC_KEY: &str = "-----BEGIN OPENSSH PRIVATE KEY-----\nb3BlbnNzaC1rZXktdjEAAAAACmFlczI1Ni1jYmMAAAAGYmNyeXB0AAAAGAAAABADWXHgPC\na5yGgqHL/h+ewUAAAAIAAAAAEAAAAzAAAAC3NzaC1lZDI1NTE5AAAAIAA3cqQv+vJyne0L\n9BtZgIm/6l8mcQTyWJ3pOwKRfYVCAAAAoNxvBP1UuIEp7sTGmvRirfK49TfAF2y/TEBx3p\n+6pHor2HRTrF7xo41DqGJoW8TKru2Eu0WXqD3nFcdtd+/qEJ6fJyOBVm2MWE/mFiW84vO1\nMkn4cy8M84Lcqbsz4S3ySi0gN8CYYHXKU/5irZYg6LyPlFQcDmysfA9DdNgkxOhRd4ReXt\njT6k//j8EpWjhVJTVslYIb+ESfBWRCvofs01g=\n-----END OPENSSH PRIVATE KEY-----\n";
    const CBC_PASSPHRASE: &str = "cbc test pass";

    #[test]
    fn verifies_the_right_passphrase() {
        assert_eq!(
            check_passphrase(ENC_KEY, ENC_PASSPHRASE),
            PassphraseCheck::Verified
        );
        assert_eq!(
            check_passphrase(CBC_KEY, CBC_PASSPHRASE),
            PassphraseCheck::Verified
        );
    }

    #[test]
    fn rejects_a_wrong_passphrase() {
        assert_eq!(
            check_passphrase(ENC_KEY, "wrong"),
            PassphraseCheck::Mismatch
        );
        assert_eq!(check_passphrase(ENC_KEY, ""), PassphraseCheck::Mismatch);
        assert_eq!(
            check_passphrase(CBC_KEY, "wrong"),
            PassphraseCheck::Mismatch
        );
    }

    #[test]
    fn reports_unencrypted_keys() {
        assert_eq!(
            check_passphrase(PLAIN_KEY, "anything"),
            PassphraseCheck::NotEncrypted
        );
    }

    #[test]
    fn reports_unsupported_formats() {
        // PEM and public keys are not OpenSSH containers.
        assert_eq!(
            check_passphrase("-----BEGIN RSA PRIVATE KEY-----\nsynthetic\n", "x"),
            PassphraseCheck::Unsupported
        );
        assert_eq!(
            check_passphrase("ssh-ed25519 AAAA user@host\n", "x"),
            PassphraseCheck::Unsupported
        );
    }

    #[test]
    fn reports_malformed_containers() {
        // Header present but the base64 is not decodable.
        assert_eq!(
            check_passphrase(
                "-----BEGIN OPENSSH PRIVATE KEY-----\n!!!\n-----END OPENSSH PRIVATE KEY-----",
                "x"
            ),
            PassphraseCheck::Malformed
        );
        // Valid base64 that is not the openssh-key-v1 magic.
        let blob = base64::engine::general_purpose::STANDARD.encode(b"not-a-key");
        let content = format!("{BEGIN_HEADER}\n{blob}\n{END_HEADER}");
        assert_eq!(check_passphrase(&content, "x"), PassphraseCheck::Malformed);
    }

    #[test]
    fn reports_unsupported_ciphers_and_kdfs() {
        // Unknown KDF.
        assert_eq!(
            check_passphrase(&synthetic_container("aes256-ctr", "none", 16), "x"),
            PassphraseCheck::Unsupported
        );
        // Unknown cipher.
        assert_eq!(
            check_passphrase(&synthetic_container("aes999-ctr", "bcrypt", 16), "x"),
            PassphraseCheck::Unsupported
        );
        // Hostile or zero rounds are refused instead of burning CPU.
        assert_eq!(
            check_passphrase(&synthetic_container("aes256-ctr", "bcrypt", u32::MAX), "x"),
            PassphraseCheck::Unsupported
        );
        assert_eq!(
            check_passphrase(&synthetic_container("aes256-ctr", "bcrypt", 0), "x"),
            PassphraseCheck::Unsupported
        );
    }

    /// Builds a minimal openssh-key-v1 container with the given cipher, KDF
    /// name and bcrypt rounds (salt included in the KDF options).
    fn synthetic_container(cipher: &str, kdf: &str, rounds: u32) -> String {
        fn put_string(buf: &mut Vec<u8>, value: &[u8]) {
            let len = u32::try_from(value.len()).unwrap_or(u32::MAX);
            buf.extend_from_slice(&len.to_be_bytes());
            buf.extend_from_slice(value);
        }
        let mut blob = Vec::new();
        blob.extend_from_slice(OPENSSH_MAGIC);
        put_string(&mut blob, cipher.as_bytes());
        put_string(&mut blob, kdf.as_bytes());
        let mut kdfoptions = Vec::new();
        put_string(&mut kdfoptions, b"salt");
        kdfoptions.extend_from_slice(&rounds.to_be_bytes());
        put_string(&mut blob, &kdfoptions);
        blob.extend_from_slice(&1u32.to_be_bytes());
        put_string(&mut blob, b"pub");
        put_string(&mut blob, b"enc");
        let b64 = base64::engine::general_purpose::STANDARD.encode(blob);
        format!("{BEGIN_HEADER}\n{b64}\n{END_HEADER}")
    }

    #[test]
    fn new_key_save_matrix() {
        let set = |pass: &str| Some(PassphraseChange::Set(Zeroizing::new(pass.to_string())));
        // Wrong passphrase on an encrypted key blocks the save.
        assert!(matches!(
            check_new_key_save(ENC_KEY, &set("wrong")),
            Err(AppError::SshKeyRejected(
                SshKeyRejection::PassphraseMismatch
            ))
        ));
        // The right passphrase saves (CTR and CBC).
        assert!(check_new_key_save(ENC_KEY, &set(ENC_PASSPHRASE)).is_ok());
        assert!(check_new_key_save(CBC_KEY, &set(CBC_PASSPHRASE)).is_ok());
        // A passphrase on an unencrypted key is refused.
        assert!(matches!(
            check_new_key_save(PLAIN_KEY, &set("anything")),
            Err(AppError::SshKeyRejected(
                SshKeyRejection::PassphraseNotNeeded
            ))
        ));
        // An encrypted key without a passphrase is refused, whatever the
        // field state: empty set, clear, kept (which belongs to the previous
        // key), or no change at all.
        for change in [
            set(""),
            Some(PassphraseChange::Clear),
            Some(PassphraseChange::Keep),
            None,
        ] {
            assert!(matches!(
                check_new_key_save(ENC_KEY, &change),
                Err(AppError::SshKeyRejected(
                    SshKeyRejection::PassphraseRequired
                ))
            ));
        }
        // An unencrypted key saves without a passphrase.
        for change in [
            Some(PassphraseChange::Clear),
            Some(PassphraseChange::Keep),
            None,
        ] {
            assert!(check_new_key_save(PLAIN_KEY, &change).is_ok());
        }
        // Unsupported formats: the passphrase cannot be verified, but an
        // encrypted key still requires one (the PEM marker is detectable).
        let pem_encrypted = "-----BEGIN RSA PRIVATE KEY-----\nProc-Type: 4,ENCRYPTED\n\nx\n";
        assert!(matches!(
            check_new_key_save(pem_encrypted, &None),
            Err(AppError::SshKeyRejected(
                SshKeyRejection::PassphraseRequired
            ))
        ));
        assert!(check_new_key_save(pem_encrypted, &set("x")).is_ok());
        let pem_plain = "-----BEGIN PRIVATE KEY-----\nx\n";
        assert!(check_new_key_save(pem_plain, &None).is_ok());
    }

    #[test]
    fn stored_key_save_matrix() {
        let set = |pass: &str| Some(PassphraseChange::Set(Zeroizing::new(pass.to_string())));
        // An entered passphrase is verified against the stored key.
        assert!(matches!(
            check_stored_key_save(Some(ENC_KEY), &set("wrong")),
            Err(AppError::SshKeyRejected(
                SshKeyRejection::PassphraseMismatch
            ))
        ));
        assert!(check_stored_key_save(Some(ENC_KEY), &set(ENC_PASSPHRASE)).is_ok());
        assert!(matches!(
            check_stored_key_save(Some(PLAIN_KEY), &set("anything")),
            Err(AppError::SshKeyRejected(
                SshKeyRejection::PassphraseNotNeeded
            ))
        ));
        // Removing the passphrase of an encrypted stored key is refused.
        assert!(matches!(
            check_stored_key_save(Some(ENC_KEY), &Some(PassphraseChange::Clear)),
            Err(AppError::SshKeyRejected(
                SshKeyRejection::PassphraseRequired
            ))
        ));
        assert!(matches!(
            check_stored_key_save(Some(ENC_KEY), &set("")),
            Err(AppError::SshKeyRejected(
                SshKeyRejection::PassphraseRequired
            ))
        ));
        // ... but allowed on an unencrypted key, and a kept passphrase is
        // left untouched.
        assert!(check_stored_key_save(Some(PLAIN_KEY), &Some(PassphraseChange::Clear)).is_ok());
        assert!(check_stored_key_save(Some(ENC_KEY), &Some(PassphraseChange::Keep)).is_ok());
        assert!(check_stored_key_save(Some(ENC_KEY), &None).is_ok());
        // No stored key available: nothing can be checked.
        assert!(check_stored_key_save(None, &set("wrong")).is_ok());
        assert!(check_stored_key_save(None, &Some(PassphraseChange::Clear)).is_ok());
    }
}
