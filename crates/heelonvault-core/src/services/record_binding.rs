//! Binds the encrypted values of an account written before `services::aad` existed.
//!
//! Idempotent and resumable: each vault is one transaction, guarded by the values that were
//! read, and a value that is already bound is left alone. The password envelope is not touched
//! here; callers replace it last, so an account only claims to be bound once it is.

use secrecy::{ExposeSecret, SecretBox};
use tracing::{info, warn};
use uuid::Uuid;

use crate::errors::AppError;
use crate::repositories::secret_repository::MetadataReplacement;
use crate::repositories::user_repository::{UserKeyMaterialRepository, UserRepository};
use crate::repositories::vault_repository::{
    BlobReplacement, HistoryBinding, MasterKeyRotationRepository, SecretBlobBinding, UserBinding,
    VaultBinding, VaultKeyBinding, VaultKeyRecord,
};
use crate::services::aad::{
    AadContext, SecretRef, UnboundLayout, is_bound, open_blob, open_unbound_blob, seal_blob,
};
use crate::services::crypto_service::CryptoService;
use crate::services::sealed_field;

/// Counts only, never values.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct BindingReport {
    pub bound: usize,
    /// Values that did not decrypt: they were already lost, and stay as they are.
    pub unreadable: usize,
    /// Vaults whose key does not open with the account key: none of their values was read.
    pub unopenable_vaults: usize,
}

impl BindingReport {
    fn add(&mut self, other: Self) {
        self.bound = self.bound.saturating_add(other.bound);
        self.unreadable = self.unreadable.saturating_add(other.unreadable);
        self.unopenable_vaults = self
            .unopenable_vaults
            .saturating_add(other.unopenable_vaults);
    }
}

/// Where the key of `vault` is stored for `user_id`.
pub(crate) fn vault_key_context(vault_id: Uuid, owned: bool, user_id: Uuid) -> AadContext {
    if owned {
        AadContext::vault_key_envelope(vault_id, user_id)
    } else {
        AadContext::vault_key_share(vault_id, user_id)
    }
}

/// Binds everything `key` protects, directly or through a vault key: vaults owned by or shared
/// with `user_id`, deleted ones included since restoring a secret brings its vault back.
///
/// One failing vault does not keep the others from being bound; its error is returned at the end.
pub(crate) async fn bind_account_records<U, V, C>(
    users: &U,
    vaults: &V,
    crypto: &C,
    user_id: Uuid,
    key: &SecretBox<Vec<u8>>,
) -> Result<BindingReport, AppError>
where
    U: UserRepository + UserKeyMaterialRepository + Sync,
    V: MasterKeyRotationRepository + Sync,
    C: CryptoService + Sync,
{
    let mut report = BindingReport::default();
    let mut first_error = None;
    for vault in vaults.list_vault_keys(user_id).await? {
        let vault_id = vault.vault_id;
        match bind_vault(vaults, crypto, user_id, key, vault).await {
            Ok(outcome) => report.add(outcome),
            Err(error) => {
                warn!(vault_id = %vault_id, error = %error, "record binding: vault not updated");
                first_error.get_or_insert(error);
            }
        }
    }
    report.add(bind_user(users, vaults, crypto, user_id, key).await?);

    if report != BindingReport::default() {
        info!(
            user_id = %user_id,
            bound = report.bound,
            unreadable = report.unreadable,
            unopenable_vaults = report.unopenable_vaults,
            "encrypted values bound to their records"
        );
    }
    match first_error {
        Some(error) => Err(error),
        None => Ok(report),
    }
}

/// Opens an unbound value and seals it for `aad`; `None` when it does not decrypt.
async fn rebind<C>(
    crypto: &C,
    key: &SecretBox<Vec<u8>>,
    previous: SecretBox<Vec<u8>>,
    layout: UnboundLayout,
    aad: &AadContext,
) -> Result<Option<BlobReplacement>, AppError>
where
    C: CryptoService + Sync,
{
    let Ok(plaintext) = open_unbound_blob(crypto, key, previous.expose_secret(), layout).await
    else {
        return Ok(None);
    };
    let bound = seal_blob(crypto, key, &plaintext, aad).await?;
    Ok(Some(BlobReplacement { previous, bound }))
}

async fn bind_vault<V, C>(
    vaults: &V,
    crypto: &C,
    user_id: Uuid,
    key: &SecretBox<Vec<u8>>,
    vault: VaultKeyRecord,
) -> Result<BindingReport, AppError>
where
    V: MasterKeyRotationRepository + Sync,
    C: CryptoService + Sync,
{
    let mut report = BindingReport::default();
    let vault_id = vault.vault_id;
    let Some(envelope) = vault.key_envelope else {
        return Ok(report);
    };
    let layout = UnboundLayout::NonceCiphertext;
    let key_aad = vault_key_context(vault_id, vault.owned, user_id);
    let was_bound = is_bound(envelope.expose_secret());
    let opened = if was_bound {
        open_blob(crypto, key, envelope.expose_secret(), &key_aad).await
    } else {
        open_unbound_blob(crypto, key, envelope.expose_secret(), layout).await
    };
    let Ok(vault_key) = opened else {
        warn!(vault_id = %vault_id, "record binding: the vault does not open with the account key");
        report.unopenable_vaults = 1;
        return Ok(report);
    };

    let mut binding = VaultBinding {
        vault_id,
        ..VaultBinding::default()
    };
    if !was_bound {
        binding.key = Some(VaultKeyBinding {
            shared_with: (!vault.owned).then_some(user_id),
            envelope: BlobReplacement {
                bound: seal_blob(crypto, key, &vault_key, &key_aad).await?,
                previous: envelope,
            },
        });
        report.bound = report.bound.saturating_add(1);
    }

    let records = vaults.list_unbound_records(vault_id).await?;
    for record in records.secrets {
        let secret = SecretRef::new(record.secret_id, vault_id);
        if let Some(previous) = record.unbound_blob {
            let aad = AadContext::secret_blob(secret, record.blob_storage);
            match rebind(crypto, &vault_key, previous, layout, &aad).await? {
                Some(blob) => {
                    binding.secret_blobs.push(SecretBlobBinding {
                        secret_id: record.secret_id,
                        blob_storage: record.blob_storage,
                        blob,
                    });
                    report.bound = report.bound.saturating_add(1);
                }
                None => {
                    warn!(secret_id = %record.secret_id, vault_id = %vault_id, "record binding: secret does not decrypt");
                    report.unreadable = report.unreadable.saturating_add(1);
                }
            }
        }
        if let Some(expected_metadata_json) = record.sealed_metadata_json {
            let (metadata_json, unreadable) =
                sealed_field::bind_metadata(crypto, &vault_key, secret, &expected_metadata_json)
                    .await?;
            report.unreadable = report.unreadable.saturating_add(unreadable);
            if let Some(metadata_json) = metadata_json {
                binding.metadata.push(MetadataReplacement {
                    secret_id: record.secret_id,
                    vault_id,
                    expected_metadata_json,
                    metadata_json,
                });
                report.bound = report.bound.saturating_add(1);
            }
        }
    }
    for record in records.history {
        let aad = AadContext::password_history(SecretRef::new(record.secret_id, vault_id));
        match rebind(crypto, &vault_key, record.blob, layout, &aad).await? {
            Some(blob) => {
                binding.history.push(HistoryBinding {
                    row_id: record.row_id,
                    blob,
                });
                report.bound = report.bound.saturating_add(1);
            }
            None => report.unreadable = report.unreadable.saturating_add(1),
        }
    }

    if !binding.is_empty() {
        vaults.apply_vault_binding(binding).await?;
    }
    Ok(report)
}

/// The values stored in the user's own row.
async fn bind_user<U, V, C>(
    users: &U,
    vaults: &V,
    crypto: &C,
    user_id: Uuid,
    key: &SecretBox<Vec<u8>>,
) -> Result<BindingReport, AppError>
where
    U: UserRepository + UserKeyMaterialRepository + Sync,
    V: MasterKeyRotationRepository + Sync,
    C: CryptoService + Sync,
{
    let mut report = BindingReport::default();
    let mut binding = UserBinding::default();
    let stored = [
        (
            users.get_totp_secret(user_id).await?,
            UnboundLayout::NonceCiphertext,
            AadContext::totp_secret(user_id),
            &mut binding.totp_secret,
        ),
        (
            users.get_recovery_phrase_envelope(user_id).await?,
            UnboundLayout::Versioned,
            AadContext::recovery_phrase_envelope(user_id),
            &mut binding.recovery_phrase_envelope,
        ),
    ];
    for (value, layout, aad, target) in stored {
        let Some(previous) = value.filter(|value| !is_bound(value.expose_secret())) else {
            continue;
        };
        *target = rebind(crypto, key, previous, layout, &aad).await?;
        if target.is_some() {
            report.bound = report.bound.saturating_add(1);
        } else {
            report.unreadable = report.unreadable.saturating_add(1);
        }
    }
    if !binding.is_empty() {
        vaults.apply_user_binding(user_id, binding).await?;
    }
    Ok(report)
}
