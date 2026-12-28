//! Associated data binding every encrypted SQLite value to the place it is stored in.
//!
//! AES-GCM alone proves that a ciphertext was produced with a key, not where it belongs: a
//! value copied to another row or column protected by the same key would still decrypt. Each
//! value is therefore encrypted with an [`AadContext`] naming its table, column, record and
//! scope; moved anywhere else, it fails authentication before any plaintext exists.
//!
//! Canonical encoding ([`AadContext::to_bytes`]), every variable field prefixed by its length
//! as a big-endian `u32` so that no two contexts share an encoding:
//!
//! ```text
//! len || "heelonvault-sqlite" || aad_version (u8)
//!     || len || table || len || column || len || record_id (16 bytes)
//!     || len || scope (kind u8, then 16 bytes unless kind = none)
//! ```
//!
//! Stored value: `"HVRB" || aad_version (u8) || nonce (12 bytes) || ciphertext || tag`.
//! [`open_blob`] requires that marker. A value written before the binding has none; only the
//! migration (`services::record_binding`) and the first login after an upgrade read those,
//! through `open_unbound_blob`, and a failed bound value is never retried without its context.
//!
//! Backup containers use their own associated data, which starts with `HVBK` (`.hvb`), `HVBA`
//! (`.hvba`) or `heelonvault/auto-backup/` (the data key of an `.hvba`). The encoding above
//! always starts with a zero byte, so no value can be accepted across these domains.

use secrecy::{ExposeSecret, SecretBox};
use uuid::Uuid;

use crate::errors::AppError;
use crate::models::{BlobStorage, SecretItem};
use crate::services::crypto_service::{
    CryptoService, ENVELOPE_VERSION, EncryptedPayload, NONCE_LEN, decode_envelope,
};

/// Domain of every value stored in the SQLite database.
pub const SQLITE_DOMAIN: &str = "heelonvault-sqlite";
/// Version of the context encoding and of the stored layout.
pub const AAD_VERSION: u8 = 1;
/// Marks a stored value as bound to its context.
pub const BOUND_BLOB_MAGIC: [u8; 4] = *b"HVRB";
const BOUND_BLOB_HEADER_LEN: usize = BOUND_BLOB_MAGIC.len() + 1 + NONCE_LEN;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Scope {
    None,
    User(Uuid),
    Vault(Uuid),
}

impl Scope {
    fn to_bytes(self) -> Vec<u8> {
        let (kind, id) = match self {
            Self::None => return vec![0],
            Self::User(id) => (1, id),
            Self::Vault(id) => (2, id),
        };
        let mut bytes = Vec::with_capacity(17);
        bytes.push(kind);
        bytes.extend_from_slice(id.as_bytes());
        bytes
    }
}

/// A secret and the vault it is in: what its encrypted values are bound to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SecretRef {
    pub secret_id: Uuid,
    pub vault_id: Uuid,
}

impl SecretRef {
    pub fn new(secret_id: Uuid, vault_id: Uuid) -> Self {
        Self {
            secret_id,
            vault_id,
        }
    }
}

impl From<&SecretItem> for SecretRef {
    fn from(item: &SecretItem) -> Self {
        Self::new(item.id, item.vault_id)
    }
}

/// A sealed value inside `secret_items.metadata_json`, bound to its JSON key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum SealedField {
    SshPassphrase,
    Totp,
}

impl SealedField {
    /// Every sealed field, for the migration of older values.
    pub const ALL: [Self; 2] = [Self::SshPassphrase, Self::Totp];

    /// The JSON key holding the sealed value.
    pub const fn json_key(self) -> &'static str {
        match self {
            Self::SshPassphrase => "ssh_passphrase_sealed",
            Self::Totp => "totp_sealed",
        }
    }

    const fn column(self) -> &'static str {
        match self {
            Self::SshPassphrase => "metadata_json/ssh_passphrase_sealed",
            Self::Totp => "metadata_json/totp_sealed",
        }
    }
}

/// Where an encrypted value is stored. Built only through the constructors below, one per
/// encrypted column, so that a caller cannot invent or forget part of a context.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AadContext {
    version: u8,
    table: &'static str,
    column: &'static str,
    record_id: Uuid,
    scope: Scope,
}

impl AadContext {
    const fn new(table: &'static str, column: &'static str, record_id: Uuid, scope: Scope) -> Self {
        Self {
            version: AAD_VERSION,
            table,
            column,
            record_id,
            scope,
        }
    }

    /// `users.password_envelope`: the account key under the password.
    pub const fn password_envelope(user_id: Uuid) -> Self {
        Self::new("users", "password_envelope", user_id, Scope::None)
    }

    /// `users.recovery_key_envelope`: the account key under the recovery phrase.
    pub const fn recovery_key_envelope(user_id: Uuid) -> Self {
        Self::new("users", "recovery_key_envelope", user_id, Scope::None)
    }

    /// `users.recovery_phrase_envelope`: the phrase itself, kept by legacy accounts only.
    pub const fn recovery_phrase_envelope(user_id: Uuid) -> Self {
        Self::new("users", "recovery_phrase_envelope", user_id, Scope::None)
    }

    /// `users.totp_secret`: the login second factor.
    pub const fn totp_secret(user_id: Uuid) -> Self {
        Self::new("users", "totp_secret", user_id, Scope::None)
    }

    /// `vaults.vault_key_envelope`: the vault key under its owner's key.
    pub const fn vault_key_envelope(vault_id: Uuid, owner_user_id: Uuid) -> Self {
        Self::new(
            "vaults",
            "vault_key_envelope",
            vault_id,
            Scope::User(owner_user_id),
        )
    }

    /// `vault_key_shares.key_envelope`: the vault key under a recipient's key.
    pub const fn vault_key_share(vault_id: Uuid, recipient_user_id: Uuid) -> Self {
        Self::new(
            "vault_key_shares",
            "key_envelope",
            vault_id,
            Scope::User(recipient_user_id),
        )
    }

    /// The value of a secret: `secret_items.secret_blob`, or `file_blob_ref` for a document.
    pub const fn secret_blob(secret: SecretRef, storage: BlobStorage) -> Self {
        let column = match storage {
            BlobStorage::Inline => "secret_blob",
            BlobStorage::File => "file_blob_ref",
        };
        Self::new(
            "secret_items",
            column,
            secret.secret_id,
            Scope::Vault(secret.vault_id),
        )
    }

    /// `password_history.encrypted_secret_blob`: a previous password of a secret.
    pub const fn password_history(secret: SecretRef) -> Self {
        Self::new(
            "password_history",
            "encrypted_secret_blob",
            secret.secret_id,
            Scope::Vault(secret.vault_id),
        )
    }

    /// A sealed field of `secret_items.metadata_json`.
    pub const fn metadata_field(secret: SecretRef, field: SealedField) -> Self {
        Self::new(
            "secret_items",
            field.column(),
            secret.secret_id,
            Scope::Vault(secret.vault_id),
        )
    }

    /// The associated data given to AES-GCM; see the module documentation.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(128);
        push_field(&mut bytes, SQLITE_DOMAIN.as_bytes());
        bytes.push(self.version);
        push_field(&mut bytes, self.table.as_bytes());
        push_field(&mut bytes, self.column.as_bytes());
        push_field(&mut bytes, self.record_id.as_bytes());
        push_field(&mut bytes, &self.scope.to_bytes());
        bytes
    }
}

/// Fields are compile-time names or 17 bytes at most: their length always fits a `u32`.
fn push_field(bytes: &mut Vec<u8>, field: &[u8]) {
    bytes.extend_from_slice(&(field.len() as u32).to_be_bytes());
    bytes.extend_from_slice(field);
}

/// Whether a stored value carries the marker of a bound value. Says nothing about its
/// authenticity: only [`open_blob`] does.
pub fn is_bound(blob: &[u8]) -> bool {
    blob.starts_with(&BOUND_BLOB_MAGIC)
}

/// Encrypts `plaintext` for the place described by `aad` and returns the value to store.
pub async fn seal_blob<C>(
    crypto: &C,
    key: &SecretBox<Vec<u8>>,
    plaintext: &SecretBox<Vec<u8>>,
    aad: &AadContext,
) -> Result<SecretBox<Vec<u8>>, AppError>
where
    C: CryptoService + Sync,
{
    let payload = crypto.encrypt_with_aad(plaintext, key, aad).await?;
    let ciphertext = payload.ciphertext.expose_secret();
    let mut blob = Vec::with_capacity(BOUND_BLOB_HEADER_LEN + ciphertext.len());
    blob.extend_from_slice(&BOUND_BLOB_MAGIC);
    blob.push(AAD_VERSION);
    blob.extend_from_slice(&payload.nonce);
    blob.extend_from_slice(ciphertext);
    Ok(SecretBox::new(Box::new(blob)))
}

/// Opens a value written by [`seal_blob`] at the place described by `aad`. A value without
/// the marker, of another version, or stored elsewhere is refused; nothing is retried.
pub async fn open_blob<C>(
    crypto: &C,
    key: &SecretBox<Vec<u8>>,
    blob: &[u8],
    aad: &AadContext,
) -> Result<SecretBox<Vec<u8>>, AppError>
where
    C: CryptoService + Sync,
{
    if !is_bound(blob) {
        return Err(AppError::Crypto(
            "encrypted value is not bound to its record".to_string(),
        ));
    }
    if blob.len() <= BOUND_BLOB_HEADER_LEN {
        return Err(AppError::Crypto("encrypted value is truncated".to_string()));
    }
    let version = blob[BOUND_BLOB_MAGIC.len()];
    if version != AAD_VERSION {
        return Err(AppError::Crypto(format!(
            "unsupported encrypted value version: {version}"
        )));
    }
    let payload = split_nonce(&blob[BOUND_BLOB_MAGIC.len() + 1..])?;
    crypto.decrypt_with_aad(&payload, key, aad).await
}

/// Layout of a value written before the binding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum UnboundLayout {
    /// `nonce || ciphertext`: vault keys, login TOTP secret, secret values and history.
    NonceCiphertext,
    /// `1 || nonce || ciphertext`: legacy recovery phrase and sealed metadata fields.
    Versioned,
}

/// Opens a value written before the binding. A bound value is refused here, so that failing
/// [`open_blob`] can never be worked around by reading it as an older one.
pub(crate) async fn open_unbound_blob<C>(
    crypto: &C,
    key: &SecretBox<Vec<u8>>,
    blob: &[u8],
    layout: UnboundLayout,
) -> Result<SecretBox<Vec<u8>>, AppError>
where
    C: CryptoService + Sync,
{
    if is_bound(blob) {
        return Err(AppError::Crypto(
            "encrypted value is bound to a record".to_string(),
        ));
    }
    let payload = match layout {
        UnboundLayout::NonceCiphertext => split_nonce(blob)?,
        UnboundLayout::Versioned => decode_envelope(blob)?,
    };
    crypto.decrypt_unbound(&payload, key).await
}

/// Whether `blob` looks like a versioned value written before the binding.
pub(crate) fn is_unbound_versioned(blob: &[u8]) -> bool {
    blob.first() == Some(&ENVELOPE_VERSION)
}

fn split_nonce(bytes: &[u8]) -> Result<EncryptedPayload, AppError> {
    match bytes.split_first_chunk::<NONCE_LEN>() {
        Some((nonce, ciphertext)) if !ciphertext.is_empty() => Ok(EncryptedPayload {
            nonce: *nonce,
            ciphertext: SecretBox::new(Box::new(ciphertext.to_vec())),
        }),
        _ => Err(AppError::Crypto("encrypted value is truncated".to_string())),
    }
}

#[cfg(test)]
mod tests {
    // `#[tokio::test]` expands to `Runtime::build().expect(..)`, which `disallowed_methods`
    // reports here. Test code stays covered by `clippy::unwrap_used` / `clippy::expect_used`,
    // enforced by `cargo clippy-secure` in CI.
    #![allow(clippy::disallowed_methods)]
    use aes_gcm::aead::consts::U12;
    use aes_gcm::aead::{Aead, Payload};
    use aes_gcm::{Aes256Gcm, KeyInit, Nonce};

    use super::*;
    use crate::services::crypto_service::CryptoServiceImpl;

    const RECORD: Uuid = Uuid::from_u128(0x0A);
    const OTHER: Uuid = Uuid::from_u128(0x0B);
    const SECRET: SecretRef = SecretRef {
        secret_id: RECORD,
        vault_id: Uuid::from_u128(0x0C),
    };
    /// Not UTF-8: a caller reaching the text conversion would report that instead.
    const NOT_TEXT: &[u8] = &[0xFF, 0xFE, 0x00, 0x9F];

    fn boxed(bytes: &[u8]) -> SecretBox<Vec<u8>> {
        SecretBox::new(Box::new(bytes.to_vec()))
    }

    fn secret_value() -> AadContext {
        AadContext::secret_blob(SECRET, BlobStorage::Inline)
    }

    fn is_authentication_failure(result: &Result<SecretBox<Vec<u8>>, AppError>) -> bool {
        matches!(result, Err(AppError::Crypto(message)) if message == "decryption failed")
    }

    #[test]
    fn the_encoding_is_frozen() {
        let mut expected = Vec::new();
        expected.extend_from_slice(b"\0\0\0\x12heelonvault-sqlite");
        expected.push(1);
        expected.extend_from_slice(b"\0\0\0\x0csecret_items");
        expected.extend_from_slice(b"\0\0\0\x0bsecret_blob");
        expected.extend_from_slice(b"\0\0\0\x10\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x0a");
        expected.extend_from_slice(b"\0\0\0\x11\x02\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x0c");
        assert_eq!(secret_value().to_bytes(), expected);
        assert!(
            AadContext::totp_secret(RECORD)
                .to_bytes()
                .ends_with(b"\0\0\0\x01\0"),
            "a context without scope says so"
        );
    }

    /// Every context an attacker could try, for the same ids.
    fn every_context() -> Vec<AadContext> {
        vec![
            AadContext::password_envelope(RECORD),
            AadContext::recovery_key_envelope(RECORD),
            AadContext::recovery_phrase_envelope(RECORD),
            AadContext::totp_secret(RECORD),
            AadContext::vault_key_envelope(RECORD, SECRET.vault_id),
            AadContext::vault_key_share(RECORD, SECRET.vault_id),
            AadContext::secret_blob(SECRET, BlobStorage::Inline),
            AadContext::secret_blob(SECRET, BlobStorage::File),
            AadContext::password_history(SECRET),
            AadContext::metadata_field(SECRET, SealedField::SshPassphrase),
            AadContext::metadata_field(SECRET, SealedField::Totp),
        ]
    }

    #[tokio::test]
    async fn a_value_opens_in_its_own_column_only() -> Result<(), AppError> {
        let crypto = CryptoServiceImpl::default();
        let key = boxed(&[7; 32]);
        for sealed_for in every_context() {
            let blob = seal_blob(&crypto, &key, &boxed(NOT_TEXT), &sealed_for).await?;
            for opened_as in every_context() {
                let opened = open_blob(&crypto, &key, blob.expose_secret(), &opened_as).await;
                if opened_as == sealed_for {
                    assert_eq!(opened?.expose_secret(), NOT_TEXT);
                } else {
                    assert!(
                        is_authentication_failure(&opened),
                        "{sealed_for:?} opened as {opened_as:?}"
                    );
                }
            }
        }
        Ok(())
    }

    #[tokio::test]
    async fn changing_any_field_of_the_context_fails_authentication() -> Result<(), AppError> {
        let crypto = CryptoServiceImpl::default();
        let key = boxed(&[7; 32]);
        let context = secret_value();
        let blob = seal_blob(&crypto, &key, &boxed(NOT_TEXT), &context).await?;
        let changed = [
            (
                "version",
                AadContext {
                    version: AAD_VERSION + 1,
                    ..context
                },
            ),
            (
                "table",
                AadContext {
                    table: "password_history",
                    ..context
                },
            ),
            (
                "column",
                AadContext {
                    column: "file_blob_ref",
                    ..context
                },
            ),
            (
                "id",
                AadContext {
                    record_id: OTHER,
                    ..context
                },
            ),
            (
                "scope id",
                AadContext {
                    scope: Scope::Vault(OTHER),
                    ..context
                },
            ),
            (
                "scope kind",
                AadContext {
                    scope: Scope::User(SECRET.vault_id),
                    ..context
                },
            ),
            (
                "no scope",
                AadContext {
                    scope: Scope::None,
                    ..context
                },
            ),
        ];
        for (field, altered) in changed {
            let opened = open_blob(&crypto, &key, blob.expose_secret(), &altered).await;
            assert!(is_authentication_failure(&opened), "{field}: {opened:?}");
        }
        assert!(
            open_blob(&crypto, &key, blob.expose_secret(), &context)
                .await
                .is_ok()
        );
        Ok(())
    }

    /// Independent of `CryptoService`: the bytes of `to_bytes` are what AES-GCM authenticates.
    #[tokio::test]
    async fn every_byte_of_the_associated_data_is_authenticated() -> Result<(), AppError> {
        let crypto = CryptoServiceImpl::default();
        let context = secret_value();
        let blob = seal_blob(&crypto, &boxed(&[7; 32]), &boxed(NOT_TEXT), &context).await?;
        let payload = split_nonce(&blob.expose_secret()[5..])?;
        let cipher = Aes256Gcm::new_from_slice(&[7; 32])
            .map_err(|error| AppError::Crypto(error.to_string()))?;
        let nonce: Nonce<U12> = payload.nonce.into();
        let open = |aad: &[u8]| {
            let msg = payload.ciphertext.expose_secret().as_slice();
            cipher.decrypt(&nonce, Payload { msg, aad })
        };

        let aad = context.to_bytes();
        assert_eq!(open(&aad).ok().as_deref(), Some(NOT_TEXT));
        for index in 0..aad.len() {
            let mut altered = aad.clone();
            altered[index] ^= 1;
            assert!(open(&altered).is_err(), "byte {index} is not authenticated");
        }
        Ok(())
    }

    #[tokio::test]
    async fn fields_split_differently_are_not_interchangeable() -> Result<(), AppError> {
        let crypto = CryptoServiceImpl::default();
        let key = boxed(&[7; 32]);
        let split = |table, column| AadContext {
            table,
            column,
            ..secret_value()
        };
        // The second pair is the one a real schema offers: a prefix moved between names.
        for (left, right) in [
            (split("ab", "c"), split("a", "bc")),
            (
                split("vault_key", "_shares/key"),
                split("vault_key_shares", "/key"),
            ),
            (split("", "users"), split("users", "")),
        ] {
            assert_ne!(left.to_bytes(), right.to_bytes());
            let blob = seal_blob(&crypto, &key, &boxed(NOT_TEXT), &left).await?;
            assert!(
                open_blob(&crypto, &key, blob.expose_secret(), &left)
                    .await
                    .is_ok()
            );
            let opened = open_blob(&crypto, &key, blob.expose_secret(), &right).await;
            assert!(is_authentication_failure(&opened));
        }
        Ok(())
    }

    #[tokio::test]
    async fn the_two_layouts_never_stand_in_for_each_other() -> Result<(), AppError> {
        let crypto = CryptoServiceImpl::default();
        let key = boxed(&[7; 32]);
        let context = secret_value();
        let bound = seal_blob(&crypto, &key, &boxed(NOT_TEXT), &context).await?;
        let bound = bound.expose_secret();

        let cipher = Aes256Gcm::new_from_slice(&[7; 32])
            .map_err(|error| AppError::Crypto(error.to_string()))?;
        let nonce: Nonce<U12> = [9_u8; NONCE_LEN].into();
        let mut unbound = [9_u8; NONCE_LEN].to_vec();
        unbound.extend(
            cipher
                .encrypt(&nonce, NOT_TEXT)
                .map_err(|_| AppError::Internal)?,
        );
        let mut unbound_versioned = vec![ENVELOPE_VERSION];
        unbound_versioned.extend_from_slice(&unbound);

        // An older value is refused as is, and relabelled as a bound one.
        for older in [&unbound, &unbound_versioned] {
            assert!(open_blob(&crypto, &key, older, &context).await.is_err());
        }
        let mut relabelled = BOUND_BLOB_MAGIC.to_vec();
        relabelled.push(AAD_VERSION);
        relabelled.extend_from_slice(&unbound);
        let opened = open_blob(&crypto, &key, &relabelled, &context).await;
        assert!(is_authentication_failure(&opened));

        // A bound value is refused by the older path, whole or without its marker.
        for layout in [UnboundLayout::NonceCiphertext, UnboundLayout::Versioned] {
            for start in [0, BOUND_BLOB_MAGIC.len(), BOUND_BLOB_MAGIC.len() + 1] {
                let opened = open_unbound_blob(&crypto, &key, &bound[start..], layout).await;
                assert!(opened.is_err(), "{layout:?} from byte {start}");
            }
        }
        // The older path does open what it is for.
        for (blob, layout) in [
            (&unbound, UnboundLayout::NonceCiphertext),
            (&unbound_versioned, UnboundLayout::Versioned),
        ] {
            let opened = open_unbound_blob(&crypto, &key, blob, layout).await?;
            assert_eq!(opened.expose_secret(), NOT_TEXT);
        }

        let mut future = bound.clone();
        future[BOUND_BLOB_MAGIC.len()] = AAD_VERSION + 1;
        assert!(open_blob(&crypto, &key, &future, &context).await.is_err());
        for length in 0..bound.len() {
            assert!(
                open_blob(&crypto, &key, &bound[..length], &context)
                    .await
                    .is_err()
            );
        }
        Ok(())
    }

    #[test]
    fn no_context_can_equal_the_associated_data_of_a_backup() {
        for context in every_context() {
            // `.hvb` and `.hvba` prefixes and the `.hvba` key wrap all start with a letter.
            assert_eq!(context.to_bytes().first(), Some(&0));
        }
    }
}
