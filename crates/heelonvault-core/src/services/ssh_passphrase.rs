//! Encrypted storage of SSH key passphrases.
//!
//! `metadata_json` is a plaintext column, so an SSH key passphrase is never stored there in
//! clear: it is sealed (AES-256-GCM under the vault key, bound to the secret and to
//! this field, base64) under [`SEALED_METADATA_KEY`]. Databases written before this change kept it in clear under
//! [`LEGACY_METADATA_KEY`]; [`seal_legacy_passphrases`] moves those values into the sealed
//! form right after unlock, and every write path refuses the legacy key.
//!
//! The SSH secret value itself (`secret_blob`) stays the raw private key: copy flows and
//! [`crate::services::secret_service::SecretService::get_secret`] are unchanged.

use secrecy::{ExposeSecret, SecretBox};
use serde_json::Value;
use tracing::warn;
use uuid::Uuid;
use zeroize::Zeroizing;

use crate::errors::AppError;
use crate::models::SecretType;
use crate::repositories::secret_repository::{MetadataReplacement, SecretRepository};
use crate::services::aad::{SealedField, SecretRef};
use crate::services::crypto_service::CryptoService;
use crate::services::sealed_field::{self, parse_object};
use crate::services::vault_service::VaultService;

/// Metadata key that held the passphrase in clear before it was sealed. Refused on write.
pub const LEGACY_METADATA_KEY: &str = "ssh_passphrase";
/// Metadata key holding the sealed passphrase (see [`crate::services::aad`]).
pub const SEALED_METADATA_KEY: &str = SealedField::SshPassphrase.json_key();

/// What a save does to the passphrase of an SSH key.
///
/// `Debug` never prints the passphrase.
pub enum PassphraseChange {
    /// Keep the passphrase currently stored for the item (none for a new item).
    Keep,
    /// Store this passphrase; an empty value removes it.
    Set(Zeroizing<String>),
    /// Remove the stored passphrase.
    Clear,
}

impl std::fmt::Debug for PassphraseChange {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::Keep => "Keep",
            Self::Set(_) => "Set(<redacted>)",
            Self::Clear => "Clear",
        })
    }
}

/// Outcome of [`seal_legacy_passphrases`]. Counts only, never values.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct LegacySealReport {
    /// Non-empty clear passphrases moved to sealed storage.
    pub sealed: usize,
    /// Empty clear passphrase keys removed: nothing to seal.
    pub cleared: usize,
    /// Items changed concurrently; they are retried at the next unlock.
    pub stale: usize,
    /// Vaults skipped because the user may not write to them.
    pub read_only_vaults: usize,
    /// Vaults that could not be opened or updated; logged, retried at the next unlock.
    pub failed_vaults: usize,
}

/// Seals `passphrase` under `vault_key`, returning the value stored under
/// [`SEALED_METADATA_KEY`].
pub async fn seal<C>(
    crypto: &C,
    vault_key: &SecretBox<Vec<u8>>,
    secret: SecretRef,
    passphrase: &str,
) -> Result<String, AppError>
where
    C: CryptoService + Sync,
{
    sealed_field::seal(
        crypto,
        vault_key,
        secret,
        SealedField::SshPassphrase,
        passphrase,
    )
    .await
}

/// Opens a value produced by [`seal`]. The result is wiped on drop.
pub async fn open<C>(
    crypto: &C,
    vault_key: &SecretBox<Vec<u8>>,
    secret: SecretRef,
    sealed: &str,
) -> Result<Zeroizing<String>, AppError>
where
    C: CryptoService + Sync,
{
    sealed_field::open(
        crypto,
        vault_key,
        secret,
        SealedField::SshPassphrase,
        sealed,
    )
    .await
}

/// Returns an error when `metadata_json` carries a passphrase in clear.
pub fn reject_plaintext(metadata_json: Option<&str>) -> Result<(), AppError> {
    let Some(raw) = metadata_json else {
        return Ok(());
    };
    match serde_json::from_str::<Value>(raw) {
        Ok(value) if value.get(LEGACY_METADATA_KEY).is_some() => Err(AppError::Validation(
            "SSH key passphrases must be sealed, not stored in metadata".to_string(),
        )),
        _ => Ok(()),
    }
}

/// Opens the passphrase stored in `metadata_json`: the sealed value, or a legacy clear value
/// not yet migrated. `Ok(None)` when there is none.
pub async fn open_from_metadata<C>(
    crypto: &C,
    vault_key: &SecretBox<Vec<u8>>,
    secret: SecretRef,
    metadata_json: Option<&str>,
) -> Result<Option<Zeroizing<String>>, AppError>
where
    C: CryptoService + Sync,
{
    let Some(object) = parse_object(metadata_json)? else {
        return Ok(None);
    };
    if let Some(sealed) = object.get(SEALED_METADATA_KEY).and_then(Value::as_str) {
        return open(crypto, vault_key, secret, sealed).await.map(Some);
    }
    Ok(object
        .get(LEGACY_METADATA_KEY)
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .map(|value| Zeroizing::new(value.to_string())))
}

/// Applies `change` to the metadata about to be saved for an SSH key.
///
/// `metadata_json` is the new metadata built by the caller; any passphrase key in it is
/// dropped. `secret` is the item and the vault it is saved in: the sealed value only opens there.
/// `current_metadata_json` is the item's metadata as stored now (read after any
/// vault move, so a kept value is sealed under `vault_key`); `None` for a new item. A kept
/// legacy clear value is sealed on the way.
pub async fn apply_change<C>(
    crypto: &C,
    vault_key: &SecretBox<Vec<u8>>,
    secret: SecretRef,
    metadata_json: Option<String>,
    current_metadata_json: Option<&str>,
    change: PassphraseChange,
) -> Result<Option<String>, AppError>
where
    C: CryptoService + Sync,
{
    let mut object = parse_object(metadata_json.as_deref())?.unwrap_or_default();
    object.remove(LEGACY_METADATA_KEY);
    object.remove(SEALED_METADATA_KEY);

    let sealed = match change {
        PassphraseChange::Clear => None,
        PassphraseChange::Set(passphrase) if passphrase.is_empty() => None,
        PassphraseChange::Set(passphrase) => {
            Some(seal(crypto, vault_key, secret, &passphrase).await?)
        }
        PassphraseChange::Keep => {
            let current = parse_object(current_metadata_json)?.unwrap_or_default();
            if let Some(sealed) = current.get(SEALED_METADATA_KEY).and_then(Value::as_str) {
                Some(sealed.to_string())
            } else {
                match current
                    .get(LEGACY_METADATA_KEY)
                    .and_then(Value::as_str)
                    .filter(|value| !value.is_empty())
                {
                    Some(clear) => Some(seal(crypto, vault_key, secret, clear).await?),
                    None => None,
                }
            }
        }
    };
    if let Some(sealed) = sealed {
        object.insert(SEALED_METADATA_KEY.to_string(), Value::String(sealed));
    }
    Ok(Some(Value::Object(object).to_string()))
}

/// Re-seals the passphrase of `metadata_json` from `source_key` to `target_key` for a vault
/// move; a legacy clear value is sealed under `target_key`. `Ok(None)` when the metadata
/// holds no passphrase and can be kept as is.
pub async fn reseal_for_move<C>(
    crypto: &C,
    source_key: &SecretBox<Vec<u8>>,
    source: SecretRef,
    target_key: &SecretBox<Vec<u8>>,
    target: SecretRef,
    metadata_json: Option<&str>,
) -> Result<Option<String>, AppError>
where
    C: CryptoService + Sync,
{
    let Some(mut object) = parse_object(metadata_json)? else {
        return Ok(None);
    };
    let passphrase = if let Some(sealed) = object.get(SEALED_METADATA_KEY).and_then(Value::as_str) {
        Some(open(crypto, source_key, source, sealed).await?)
    } else if object.contains_key(LEGACY_METADATA_KEY) {
        Some(Zeroizing::new(
            object
                .get(LEGACY_METADATA_KEY)
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string(),
        ))
    } else {
        return Ok(None);
    };
    object.remove(LEGACY_METADATA_KEY);
    object.remove(SEALED_METADATA_KEY);
    if let Some(passphrase) = passphrase.filter(|value| !value.is_empty()) {
        object.insert(
            SEALED_METADATA_KEY.to_string(),
            Value::String(seal(crypto, target_key, target, &passphrase).await?),
        );
    }
    Ok(Some(Value::Object(object).to_string()))
}

/// Seals every legacy clear passphrase of the vaults `user_id` may write to, one transaction
/// per vault. A vault that fails is logged and counted, never fatal: the next unlock retries.
pub async fn seal_legacy_passphrases<V, S, C>(
    vaults: &V,
    secrets: &S,
    crypto: &C,
    user_id: Uuid,
    master_key: &SecretBox<Vec<u8>>,
) -> Result<LegacySealReport, AppError>
where
    V: VaultService + Sync,
    S: SecretRepository + Sync,
    C: CryptoService + Sync,
{
    let mut report = LegacySealReport::default();
    for vault in vaults.list_user_vaults(user_id).await? {
        let writable = match vaults.get_vault_access_for_user(user_id, vault.id).await {
            Ok(Some(access)) => access.role.can_write(),
            Ok(None) => false,
            Err(error) => {
                warn!(vault_id = %vault.id, error = %error, "passphrase sealing: vault access check failed");
                report.failed_vaults = report.failed_vaults.saturating_add(1);
                continue;
            }
        };
        match seal_vault(
            vaults, secrets, crypto, user_id, vault.id, master_key, writable,
        )
        .await
        {
            Ok(VaultOutcome::ReadOnly) => {
                report.read_only_vaults = report.read_only_vaults.saturating_add(1);
            }
            Ok(VaultOutcome::Done {
                sealed,
                cleared,
                stale,
            }) => {
                report.sealed = report.sealed.saturating_add(sealed);
                report.cleared = report.cleared.saturating_add(cleared);
                report.stale = report.stale.saturating_add(stale);
            }
            Err(error) => {
                warn!(vault_id = %vault.id, error = %error, "passphrase sealing: vault skipped");
                report.failed_vaults = report.failed_vaults.saturating_add(1);
            }
        }
    }
    Ok(report)
}

enum VaultOutcome {
    ReadOnly,
    Done {
        sealed: usize,
        cleared: usize,
        stale: usize,
    },
}

async fn seal_vault<V, S, C>(
    vaults: &V,
    secrets: &S,
    crypto: &C,
    user_id: Uuid,
    vault_id: Uuid,
    master_key: &SecretBox<Vec<u8>>,
    writable: bool,
) -> Result<VaultOutcome, AppError>
where
    V: VaultService + Sync,
    S: SecretRepository + Sync,
    C: CryptoService + Sync,
{
    let mut items = secrets.list_by_vault_id(vault_id).await?;
    items.extend(secrets.list_trash_by_vault_id(vault_id).await?);
    let pending: Vec<_> = items
        .into_iter()
        .filter(|item| matches!(item.secret_type, SecretType::SshKey))
        .filter_map(|item| {
            let raw = item.metadata_json?;
            let has_legacy = parse_object(Some(&raw))
                .ok()
                .flatten()
                .is_some_and(|object| object.contains_key(LEGACY_METADATA_KEY));
            has_legacy.then_some((item.id, raw))
        })
        .collect();
    if pending.is_empty() {
        return Ok(VaultOutcome::Done {
            sealed: 0,
            cleared: 0,
            stale: 0,
        });
    }
    if !writable {
        return Ok(VaultOutcome::ReadOnly);
    }

    let vault_key = vaults
        .open_vault_for_user(
            user_id,
            vault_id,
            SecretBox::new(Box::new(master_key.expose_secret().clone())),
        )
        .await?;
    let mut replacements = Vec::with_capacity(pending.len());
    // Items whose new metadata holds a sealed value; the others only lose an empty key.
    let mut sealing = std::collections::HashSet::new();
    for (secret_id, raw) in pending {
        let secret = SecretRef::new(secret_id, vault_id);
        let Some(metadata_json) =
            reseal_for_move(crypto, &vault_key, secret, &vault_key, secret, Some(&raw)).await?
        else {
            continue;
        };
        if metadata_json.contains(SEALED_METADATA_KEY) {
            sealing.insert(secret_id);
        }
        replacements.push(MetadataReplacement {
            secret_id,
            vault_id,
            expected_metadata_json: raw,
            metadata_json,
        });
    }
    let total = replacements.len();
    let applied = secrets.replace_metadata(replacements).await?;
    let sealed = applied.iter().filter(|id| sealing.contains(*id)).count();
    Ok(VaultOutcome::Done {
        sealed,
        cleared: applied.len().saturating_sub(sealed),
        stale: total.saturating_sub(applied.len()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::crypto_service::CryptoServiceImpl;
    use serde_json::Map;

    const SECRET: SecretRef = SecretRef {
        secret_id: uuid::Uuid::from_u128(1),
        vault_id: uuid::Uuid::from_u128(2),
    };
    /// The same secret after a move to another vault.
    const MOVED: SecretRef = SecretRef {
        secret_id: uuid::Uuid::from_u128(1),
        vault_id: uuid::Uuid::from_u128(3),
    };

    fn block_on(
        test: impl std::future::Future<Output = Result<(), AppError>>,
    ) -> Result<(), AppError> {
        tokio::runtime::Builder::new_current_thread()
            .build()?
            .block_on(test)
    }

    fn key(byte: u8) -> SecretBox<Vec<u8>> {
        SecretBox::new(Box::new(vec![byte; 32]))
    }

    fn object(raw: &str) -> Result<Map<String, Value>, AppError> {
        parse_object(Some(raw))?.ok_or_else(|| AppError::Validation("empty".to_string()))
    }

    #[test]
    fn seal_round_trips_and_hides_the_value() -> Result<(), AppError> {
        block_on(async {
            let crypto = CryptoServiceImpl::default();
            let sealed = seal(&crypto, &key(1), SECRET, "synthetic-passphrase").await?;
            assert!(!sealed.contains("synthetic"));
            assert_eq!(
                open(&crypto, &key(1), SECRET, &sealed).await?.as_str(),
                "synthetic-passphrase"
            );
            assert!(open(&crypto, &key(2), SECRET, &sealed).await.is_err());
            Ok(())
        })
    }

    #[test]
    fn apply_change_never_writes_the_clear_key() -> Result<(), AppError> {
        block_on(async {
            let crypto = CryptoServiceImpl::default();
            let built = Some(r#"{"ssh_public_key":"pub","ssh_passphrase":"leak"}"#.to_string());
            let saved = apply_change(
                &crypto,
                &key(1),
                SECRET,
                built,
                None,
                PassphraseChange::Set(Zeroizing::new("synthetic".to_string())),
            )
            .await?
            .ok_or_else(|| AppError::Validation("no metadata".to_string()))?;
            assert!(!saved.contains("leak") && !saved.contains("synthetic"));
            reject_plaintext(Some(&saved))?;
            let stored = object(&saved)?;
            assert_eq!(stored["ssh_public_key"], "pub");
            let opened = open_from_metadata(&crypto, &key(1), SECRET, Some(&saved)).await?;
            assert_eq!(opened.as_deref().map(String::as_str), Some("synthetic"));
            Ok(())
        })
    }

    #[test]
    fn keep_copies_the_current_value_and_seals_a_legacy_one() -> Result<(), AppError> {
        block_on(async {
            let crypto = CryptoServiceImpl::default();
            let current = format!(
                r#"{{"{SEALED_METADATA_KEY}":"{}"}}"#,
                seal(&crypto, &key(1), SECRET, "kept").await?
            );
            let saved = apply_change(
                &crypto,
                &key(1),
                SECRET,
                Some("{}".to_string()),
                Some(&current),
                PassphraseChange::Keep,
            )
            .await?;
            let opened = open_from_metadata(&crypto, &key(1), SECRET, saved.as_deref()).await?;
            assert_eq!(opened.as_deref().map(String::as_str), Some("kept"));

            let legacy = r#"{"ssh_passphrase":"legacy"}"#;
            let saved = apply_change(
                &crypto,
                &key(1),
                SECRET,
                None,
                Some(legacy),
                PassphraseChange::Keep,
            )
            .await?;
            reject_plaintext(saved.as_deref())?;
            let opened = open_from_metadata(&crypto, &key(1), SECRET, saved.as_deref()).await?;
            assert_eq!(opened.as_deref().map(String::as_str), Some("legacy"));

            for change in [
                PassphraseChange::Clear,
                PassphraseChange::Set(Zeroizing::new(String::new())),
            ] {
                let saved =
                    apply_change(&crypto, &key(1), SECRET, None, Some(&current), change).await?;
                assert_eq!(saved.as_deref(), Some("{}"));
            }
            Ok(())
        })
    }

    #[test]
    fn reseal_moves_the_value_to_the_target_key() -> Result<(), AppError> {
        block_on(async {
            let crypto = CryptoServiceImpl::default();
            let source = format!(
                r#"{{"notes":"n","{SEALED_METADATA_KEY}":"{}"}}"#,
                seal(&crypto, &key(1), SECRET, "moved").await?
            );
            let moved =
                reseal_for_move(&crypto, &key(1), SECRET, &key(2), MOVED, Some(&source)).await?;
            let opened = open_from_metadata(&crypto, &key(2), MOVED, moved.as_deref()).await?;
            assert_eq!(opened.as_deref().map(String::as_str), Some("moved"));
            assert!(
                open_from_metadata(&crypto, &key(1), SECRET, moved.as_deref())
                    .await
                    .is_err()
            );
            assert_eq!(
                reseal_for_move(
                    &crypto,
                    &key(1),
                    SECRET,
                    &key(2),
                    MOVED,
                    Some(r#"{"notes":"n"}"#)
                )
                .await?,
                None
            );
            Ok(())
        })
    }

    #[test]
    fn plaintext_key_is_refused_and_debug_is_redacted() {
        assert!(reject_plaintext(Some(r#"{"ssh_passphrase":""}"#)).is_err());
        assert!(reject_plaintext(Some(r#"{"ssh_public_key":"pub"}"#)).is_ok());
        assert!(reject_plaintext(None).is_ok());
        let change = PassphraseChange::Set(Zeroizing::new("synthetic".to_string()));
        assert_eq!(format!("{change:?}"), "Set(<redacted>)");
    }
}
