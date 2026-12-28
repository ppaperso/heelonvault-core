//! SSH key passphrases are sealed under the vault key, never stored in clear metadata (#154).
//!
//! Synthetic data on a migrated temporary database only.

mod support;

use std::sync::Arc;

use heelonvault_core::errors::AppError;
use heelonvault_core::models::SecretType;
use heelonvault_core::repositories::secret_repository::{
    MetadataReplacement, SecretRepository, SqlxSecretRepository,
};
use heelonvault_core::repositories::user_repository::SqlxUserRepository;
use heelonvault_core::repositories::vault_repository::SqlxVaultRepository;
use heelonvault_core::services::aad::SecretRef;
use heelonvault_core::services::audit_log_service::NoOpAuditLogService;
use heelonvault_core::services::secret_service::{SecretService, SecretServiceImpl};
use heelonvault_core::services::ssh_passphrase::{
    self, LEGACY_METADATA_KEY, LegacySealReport, SEALED_METADATA_KEY,
};
use heelonvault_core::services::vault_service::VaultServiceImpl;
use secrecy::{ExposeSecret, SecretBox};
use uuid::Uuid;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const PASSPHRASE: &str = "synthetic-ssh-passphrase-154";
const PRIVATE_KEY: &str = "-----BEGIN OPENSSH PRIVATE KEY-----\nsynthetic\n-----END";

fn key(bytes: &[u8; 32]) -> SecretBox<Vec<u8>> {
    SecretBox::new(Box::new(bytes.to_vec()))
}

async fn metadata_of(pool: &sqlx::SqlitePool, id: Uuid) -> Result<String, sqlx::Error> {
    sqlx::query_scalar("SELECT metadata_json FROM secret_items WHERE id = ?1")
        .bind(id.to_string())
        .fetch_one(pool)
        .await
}

#[test]
fn legacy_passphrases_are_sealed_and_follow_vault_moves() -> TestResult {
    tokio::runtime::Runtime::new()?.block_on(async {
        let account = support::bootstrap_account().await?;
        let pool = account.pool.clone();
        let key_a = [3_u8; 32];
        let key_b = [4_u8; 32];
        let vault_a =
            support::create_vault(&pool, account.user_id, &account.account_key, &key_a).await?;
        let vault_b =
            support::create_vault(&pool, account.user_id, &account.account_key, &key_b).await?;
        let secrets = SecretServiceImpl::new(
            SqlxSecretRepository::new(pool.clone()),
            support::fast_crypto(),
            Arc::new(NoOpAuditLogService),
        );
        let vaults = VaultServiceImpl::new(
            SqlxVaultRepository::new(pool.clone()),
            SqlxVaultRepository::new(pool.clone()),
            SqlxUserRepository::new(pool.clone()),
            Arc::new(NoOpAuditLogService),
            support::fast_crypto(),
        );
        let legacy =
            format!(r#"{{"ssh_public_key":"pub","{LEGACY_METADATA_KEY}":"{PASSPHRASE}"}}"#);

        // Write paths refuse a clear passphrase.
        let refused = secrets
            .create_secret(
                vault_a,
                SecretType::SshKey,
                Some("refused".to_string()),
                Some(legacy.clone()),
                None,
                None,
                support::secret(PRIVATE_KEY),
                key(&key_a),
            )
            .await;
        assert!(matches!(refused, Err(AppError::Validation(_))));

        // Two keys as an earlier version stored them: one active, one in the trash.
        let mut ids = Vec::new();
        for title in ["active", "trashed"] {
            let item = secrets
                .create_secret(
                    vault_a,
                    SecretType::SshKey,
                    Some(title.to_string()),
                    Some(r#"{"ssh_public_key":"pub"}"#.to_string()),
                    None,
                    None,
                    support::secret(PRIVATE_KEY),
                    key(&key_a),
                )
                .await?;
            sqlx::query("UPDATE secret_items SET metadata_json = ?1 WHERE id = ?2")
                .bind(&legacy)
                .bind(item.id.to_string())
                .execute(&pool)
                .await?;
            ids.push(item.id);
        }
        let (active, trashed) = (ids[0], ids[1]);
        secrets.soft_delete(trashed).await?;

        // An earlier editor also wrote an empty clear key when the field was blank.
        let blank = secrets
            .create_secret(
                vault_a,
                SecretType::SshKey,
                Some("blank".to_string()),
                Some(r#"{"ssh_public_key":"pub"}"#.to_string()),
                None,
                None,
                support::secret(PRIVATE_KEY),
                key(&key_a),
            )
            .await?;
        sqlx::query("UPDATE secret_items SET metadata_json = ?1 WHERE id = ?2")
            .bind(format!(
                r#"{{"ssh_public_key":"pub","{LEGACY_METADATA_KEY}":""}}"#
            ))
            .bind(blank.id.to_string())
            .execute(&pool)
            .await?;
        let refused = secrets
            .update_secret(
                active,
                None,
                Some(legacy.clone()),
                None,
                None,
                None,
                key(&key_a),
                None,
            )
            .await;
        assert!(matches!(refused, Err(AppError::Validation(_))));
        assert!(support::db_files_contain(
            &account.db_path,
            PASSPHRASE.as_bytes()
        ));

        // Unlock-time migration seals both, then has nothing left to do.
        let repo = SqlxSecretRepository::new(pool.clone());
        let master = key(account.account_key.as_slice().try_into()?);
        let crypto = support::fast_crypto();
        let report = ssh_passphrase::seal_legacy_passphrases(
            &vaults,
            &repo,
            &crypto,
            account.user_id,
            &master,
        )
        .await?;
        assert_eq!(report.sealed, 2, "non-empty clear passphrases are sealed");
        assert_eq!(report.cleared, 1, "an empty clear key is only removed");
        assert_eq!((report.stale, report.failed_vaults), (0, 0));
        let blank_stored = metadata_of(&pool, blank.id).await?;
        assert!(
            !blank_stored.contains(&format!(r#""{LEGACY_METADATA_KEY}""#))
                && !blank_stored.contains(SEALED_METADATA_KEY)
        );
        let again = ssh_passphrase::seal_legacy_passphrases(
            &vaults,
            &repo,
            &crypto,
            account.user_id,
            &master,
        )
        .await?;
        assert_eq!(again, LegacySealReport::default());

        for id in [active, trashed] {
            let stored = metadata_of(&pool, id).await?;
            assert!(stored.contains(SEALED_METADATA_KEY));
            assert!(!stored.contains(&format!(r#""{LEGACY_METADATA_KEY}""#)));
            assert!(!stored.contains(PASSPHRASE));
            let opened = ssh_passphrase::open_from_metadata(
                &crypto,
                &key(&key_a),
                SecretRef::new(id, vault_a),
                Some(&stored),
            )
            .await?;
            assert_eq!(opened.as_deref().map(String::as_str), Some(PASSPHRASE));
        }
        // secure_delete overwrote the clear value; after a checkpoint no file holds it.
        sqlx::query("PRAGMA wal_checkpoint(TRUNCATE)")
            .execute(&pool)
            .await?;
        assert!(!support::db_files_contain(
            &account.db_path,
            PASSPHRASE.as_bytes()
        ));

        // A move re-seals the passphrase under the target vault key with the value.
        secrets
            .move_secret(active, vault_b, key(&key_a), key(&key_b))
            .await?;
        let moved = metadata_of(&pool, active).await?;
        let opened = ssh_passphrase::open_from_metadata(
            &crypto,
            &key(&key_b),
            SecretRef::new(active, vault_b),
            Some(&moved),
        )
        .await?;
        assert_eq!(opened.as_deref().map(String::as_str), Some(PASSPHRASE));
        assert!(
            ssh_passphrase::open_from_metadata(
                &crypto,
                &key(&key_a),
                SecretRef::new(active, vault_b),
                Some(&moved)
            )
            .await
            .is_err()
        );
        let value = secrets.get_secret(active, key(&key_b)).await?;
        assert_eq!(
            value.secret_value.expose_secret().as_slice(),
            PRIVATE_KEY.as_bytes()
        );

        // A replacement whose expected metadata is stale is not applied.
        let applied = repo
            .replace_metadata(vec![MetadataReplacement {
                secret_id: active,
                vault_id: vault_b,
                expected_metadata_json: "{}".to_string(),
                metadata_json: r#"{"overwritten":true}"#.to_string(),
            }])
            .await?;
        assert!(applied.is_empty());
        assert_eq!(metadata_of(&pool, active).await?, moved);
        Ok(())
    })
}
