mod support;

use std::sync::Arc;

use heelonvault_core::errors::AppError;
use heelonvault_core::repositories::secret_repository::{
    PasswordRotation, SecretRepository, SqlxSecretRepository,
};
use heelonvault_core::services::audit_log_service::NoOpAuditLogService;
use heelonvault_core::services::backup_service::{BackupService, BackupServiceImpl};
use heelonvault_core::services::secret_service::{SecretService, SecretServiceImpl};
use secrecy::{ExposeSecret, SecretBox};

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[test]
fn password_rotation_history_survives_moves_and_backups() -> TestResult {
    tokio::runtime::Runtime::new()?.block_on(async {
        let account = support::bootstrap_account().await?;
        let key = [7_u8; 32];
        let other_key = [8_u8; 32];
        let vault =
            support::create_vault(&account.pool, account.user_id, &account.account_key, &key)
                .await?;
        let other = support::create_vault(
            &account.pool,
            account.user_id,
            &account.account_key,
            &other_key,
        )
        .await?;
        let initial = "synthetic-history-value-00";
        let (id, initial_blob) =
            support::insert_secret(&account.pool, vault, &key, initial.as_bytes()).await?;
        let service = SecretServiceImpl::new(
            SqlxSecretRepository::new(account.pool.clone()),
            support::fast_crypto(),
            Arc::new(NoOpAuditLogService),
        );
        let key_box = |key: &[u8; 32]| SecretBox::new(Box::new(key.to_vec()));

        for n in 1..=11 {
            service
                .update_secret(
                    id,
                    Some(format!("title-{n}")),
                    Some(format!(
                        r#"{{"rotation":{n},"password_kind":"passphrase","generator_recipe":{{"kind":"passphrase"}}}}"#
                    )),
                    None,
                    None,
                    Some(support::secret(&format!("synthetic-history-value-{n:02}"))),
                    key_box(&key),
                    None,
                )
                .await?;
        }
        let repo = SqlxSecretRepository::new(account.pool.clone());
        assert_eq!(repo.password_history(id).await?.len(), 10);
        for n in [1, 5, 10, 11] {
            let result = service
                .update_secret(
                    id,
                    Some("must-not-save".to_string()),
                    Some(r#"{"password_kind":"passphrase"}"#.to_string()),
                    None,
                    None,
                    Some(support::secret(&format!("synthetic-history-value-{n:02}"))),
                    key_box(&key),
                    None,
                )
                .await;
            assert!(matches!(result, Err(AppError::PasswordReused)));
        }
        let item = repo.get_by_id(id).await?.ok_or("missing secret")?;
        assert_eq!(item.title.as_deref(), Some("title-11"));
        let metadata: serde_json::Value =
            serde_json::from_str(item.metadata_json.as_deref().ok_or("missing metadata")?)?;
        assert_eq!(metadata["rotation"], 11);
        assert_eq!(metadata["password_kind"], "passphrase");
        let stale_update = repo
            .rotate_password(PasswordRotation {
                secret_id: id,
                vault_id: vault,
                title: Some("stale".to_string()),
                metadata_json: None,
                tags: None,
                expires_at: None,
                previous_blob: SecretBox::new(Box::new(initial_blob)),
                history_blob: SecretBox::new(Box::new(Vec::new())),
                new_blob: SecretBox::new(Box::new(item.secret_blob.expose_secret().clone())),
            })
            .await;
        assert!(matches!(stale_update, Err(AppError::Conflict(_))));
        assert_eq!(repo.password_history(id).await?.len(), 10);
        repo.update_secret_metadata(
            id,
            Some("title-11".to_string()),
            Some(r#"{"password_kind":"password","generator_recipe":{"kind":"password"},"category":"new"}"#.to_string()),
            None,
            None,
        )
        .await?;
        let updated = repo.get_by_id(id).await?.ok_or("missing secret")?;
        let metadata: serde_json::Value =
            serde_json::from_str(updated.metadata_json.as_deref().ok_or("missing metadata")?)?;
        assert_eq!(metadata["password_kind"], "passphrase");
        assert_eq!(metadata["generator_recipe"]["kind"], "passphrase");
        assert_eq!(metadata["category"], "new");
        let wrong_key = service
            .update_secret(
                id,
                Some("must-not-save".to_string()),
                None,
                None,
                None,
                Some(support::secret("synthetic-history-wrong-key")),
                key_box(&other_key),
                None,
            )
            .await;
        assert!(matches!(wrong_key, Err(AppError::Crypto(_))));
        assert_eq!(
            repo.get_by_id(id).await?.ok_or("missing secret")?.title.as_deref(),
            Some("title-11")
        );
        assert_eq!(
            service
                .get_secret(id, key_box(&key))
                .await?
                .secret_value
                .expose_secret(),
            b"synthetic-history-value-11"
        );
        for n in 0..=11 {
            let value = format!("synthetic-history-value-{n:02}");
            assert!(!support::db_files_contain(&account.db_path, value.as_bytes()));
        }

        sqlx::query(
            "CREATE TRIGGER reject_history BEFORE INSERT ON password_history
             BEGIN SELECT RAISE(ABORT, 'synthetic failure'); END",
        )
        .execute(&account.pool)
        .await?;
        assert!(
            service
                .update_secret(
                    id,
                    Some("must-rollback".to_string()),
                    None,
                    None,
                    None,
                    Some(support::secret("synthetic-history-failure")),
                    key_box(&key),
                    None,
                )
                .await
                .is_err()
        );
        sqlx::query("DROP TRIGGER reject_history")
            .execute(&account.pool)
            .await?;
        assert_eq!(
            repo.get_by_id(id)
                .await?
                .ok_or("missing secret")?
                .title
                .as_deref(),
            Some("title-11")
        );
        assert_eq!(repo.password_history(id).await?.len(), 10);
        assert_eq!(
            service
                .get_secret(id, key_box(&key))
                .await?
                .secret_value
                .expose_secret(),
            b"synthetic-history-value-11"
        );

        service
            .move_secret(id, other, key_box(&key), key_box(&other_key))
            .await?;
        let result = service
            .update_secret(
                id,
                Some("must-not-save".to_string()),
                None,
                None,
                None,
                Some(support::secret("synthetic-history-value-01")),
                key_box(&other_key),
                None,
            )
            .await;
        assert!(matches!(result, Err(AppError::PasswordReused)));

        sqlx::query("PRAGMA wal_checkpoint(TRUNCATE)")
            .execute(&account.pool)
            .await?;
        let backup = BackupServiceImpl::new();
        let backup_path = account.dir.path().join("history.hvb");
        let restored_path = account.dir.path().join("restored.db");
        backup.export_hvb_with_recovery_key(
            &account.db_path,
            &backup_path,
            &account.recovery_phrase,
        )?;
        backup.import_hvb_with_recovery_key(
            &backup_path,
            &account.recovery_phrase,
            &restored_path,
        )?;
        let restored_pool = support::open_pool(&restored_path).await?;
        let restored = SecretServiceImpl::new(
            SqlxSecretRepository::new(restored_pool),
            support::fast_crypto(),
            Arc::new(NoOpAuditLogService),
        );
        let result = restored
            .update_secret(
                id,
                None,
                None,
                None,
                None,
                Some(support::secret("synthetic-history-value-01")),
                key_box(&other_key),
                None,
            )
            .await;
        assert!(matches!(result, Err(AppError::PasswordReused)));
        // The eleventh-oldest value has aged out.
        restored
            .update_secret(
                id,
                None,
                None,
                None,
                None,
                Some(support::secret(initial)),
                key_box(&other_key),
                None,
            )
            .await?;
        service.soft_delete(id).await?;
        service.permanent_delete(id, other).await?;
        assert!(repo.password_history(id).await?.is_empty());
        Ok(())
    })
}
