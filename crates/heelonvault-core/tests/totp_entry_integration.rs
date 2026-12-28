//! Site TOTP keys are sealed under the vault key and follow vault moves (#159).
//!
//! Synthetic data on a migrated temporary database only.

mod support;

use std::sync::Arc;

use heelonvault_core::errors::AppError;
use heelonvault_core::models::SecretType;
use heelonvault_core::repositories::secret_repository::{
    PasswordMove, SecretRepository, SqlxSecretRepository,
};
use heelonvault_core::services::aad::SecretRef;
use heelonvault_core::services::audit_log_service::NoOpAuditLogService;
use heelonvault_core::services::secret_service::{SecretService, SecretServiceImpl};
use heelonvault_core::services::totp_entry::{self, TotpChange, TotpConfig};
use secrecy::SecretBox;
use uuid::Uuid;

type TestResult = Result<(), Box<dyn std::error::Error>>;

/// Synthetic 160-bit key, never a real account's.
const TOTP_KEY: &str = "KRUGS4ZANFZSAYJAONUW45DIMV2GSYZAORXXI4BA";

fn key(bytes: &[u8; 32]) -> SecretBox<Vec<u8>> {
    SecretBox::new(Box::new(bytes.to_vec()))
}

async fn metadata_of(pool: &sqlx::SqlitePool, id: Uuid) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar("SELECT metadata_json FROM secret_items WHERE id = ?1")
        .bind(id.to_string())
        .fetch_one(pool)
        .await
}

#[test]
fn sealed_totp_survives_a_vault_move_and_stale_moves_are_refused() -> TestResult {
    tokio::runtime::Runtime::new()?.block_on(async {
        let account = support::bootstrap_account().await?;
        let pool = account.pool.clone();
        let key_a = [5_u8; 32];
        let key_b = [6_u8; 32];
        let vault_a =
            support::create_vault(&pool, account.user_id, &account.account_key, &key_a).await?;
        let vault_b =
            support::create_vault(&pool, account.user_id, &account.account_key, &key_b).await?;
        let secrets = SecretServiceImpl::new(
            SqlxSecretRepository::new(pool.clone()),
            support::fast_crypto(),
            Arc::new(NoOpAuditLogService),
        );
        let crypto = support::fast_crypto();
        let expected = TotpConfig::parse(TOTP_KEY)?.code_at(1_234_567_890);

        // The sealed key is bound to the id of its secret, so the id is chosen first.
        let secret_id = Uuid::new_v4();
        let metadata = totp_entry::apply_change(
            &crypto,
            &key(&key_a),
            SecretRef::new(secret_id, vault_a),
            Some(r#"{"login":"alice"}"#.to_string()),
            None,
            TotpChange::Set(TotpConfig::parse(TOTP_KEY)?),
        )
        .await?;
        let item = secrets
            .create_secret_with_id(
                secret_id,
                vault_a,
                SecretType::Password,
                Some("site".to_string()),
                metadata,
                None,
                None,
                support::secret("synthetic-password-159"),
                key(&key_a),
            )
            .await?;
        assert!(!support::db_files_contain(
            &account.db_path,
            TOTP_KEY.as_bytes()
        ));

        // A stale metadata read is refused, and nothing moves.
        let repo = SqlxSecretRepository::new(pool.clone());
        let stored = repo.get_by_id(item.id).await?.ok_or("missing secret")?;
        let stale = repo
            .move_password(PasswordMove {
                secret_id: item.id,
                source_vault_id: vault_a,
                target_vault_id: vault_b,
                previous_blob: SecretBox::new(Box::new(
                    secrecy::ExposeSecret::expose_secret(&stored.secret_blob).clone(),
                )),
                new_blob: SecretBox::new(Box::new(
                    secrecy::ExposeSecret::expose_secret(&stored.secret_blob).clone(),
                )),
                history: Vec::new(),
                previous_metadata_json: Some("{}".to_string()),
                metadata_json: Some("{}".to_string()),
            })
            .await;
        assert!(matches!(stale, Err(AppError::Conflict(_))));
        assert_eq!(metadata_of(&pool, item.id).await?, stored.metadata_json);

        // The move re-seals the TOTP under the target vault key.
        secrets
            .move_secret(item.id, vault_b, key(&key_a), key(&key_b))
            .await?;
        let moved = metadata_of(&pool, item.id).await?;
        assert_ne!(moved, stored.metadata_json);
        let opened = totp_entry::open_from_metadata(
            &crypto,
            &key(&key_b),
            SecretRef::new(secret_id, vault_b),
            moved.as_deref(),
        )
        .await?
        .ok_or("TOTP lost by the move")?;
        assert_eq!(opened.code_at(1_234_567_890).code(), expected.code());
        assert!(
            totp_entry::open_from_metadata(
                &crypto,
                &key(&key_a),
                SecretRef::new(secret_id, vault_b),
                moved.as_deref()
            )
            .await
            .is_err()
        );
        assert!(moved.as_deref().is_some_and(|raw| raw.contains("alice")));
        assert!(!support::db_files_contain(
            &account.db_path,
            TOTP_KEY.as_bytes()
        ));
        Ok(())
    })
}
