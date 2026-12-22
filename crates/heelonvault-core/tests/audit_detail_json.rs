//! Audit event details stay valid JSON whatever the titles and names hold (#161).
//!
//! Synthetic data on a migrated temporary database only.

mod support;

use std::sync::{Arc, Mutex};

use heelonvault_core::errors::AppError;
use heelonvault_core::models::{AuditAction, AuditLogEntry, SecretType};
use heelonvault_core::repositories::secret_repository::SqlxSecretRepository;
use heelonvault_core::repositories::user_repository::SqlxUserRepository;
use heelonvault_core::repositories::vault_repository::SqlxVaultRepository;
use heelonvault_core::services::audit_log_service::AuditLogService;
use heelonvault_core::services::secret_service::{SecretService, SecretServiceImpl};
use heelonvault_core::services::vault_service::{VaultService, VaultServiceImpl};
use secrecy::SecretBox;
use serde_json::Value;
use uuid::Uuid;

type TestResult = Result<(), Box<dyn std::error::Error>>;

/// Quote, backslash, control characters and non-ASCII text.
const TRICKY: &str = "My \"bank\" \\ C:\\temp\t\n\u{1}é";

/// Keeps every recorded detail.
#[derive(Default)]
struct RecordingAudit {
    details: Mutex<Vec<(AuditAction, Option<String>)>>,
}

impl AuditLogService for RecordingAudit {
    async fn record_event(
        &self,
        _actor_user_id: Option<Uuid>,
        action: AuditAction,
        _target_type: Option<&str>,
        _target_id: Option<&str>,
        detail: Option<&str>,
    ) -> Result<(), AppError> {
        self.details
            .lock()
            .map_err(|_| AppError::Storage("audit lock poisoned".to_string()))?
            .push((action, detail.map(str::to_string)));
        Ok(())
    }

    async fn list_recent(
        &self,
        _requester_id: Uuid,
        _limit: u32,
    ) -> Result<Vec<AuditLogEntry>, AppError> {
        Ok(Vec::new())
    }

    async fn list_for_user(
        &self,
        _requester_id: Uuid,
        _actor_id: Uuid,
        _limit: u32,
    ) -> Result<Vec<AuditLogEntry>, AppError> {
        Ok(Vec::new())
    }

    async fn list_for_target(
        &self,
        _requester_id: Uuid,
        _target_type: &str,
        _target_id: &str,
        _limit: u32,
    ) -> Result<Vec<AuditLogEntry>, AppError> {
        Ok(Vec::new())
    }
}

#[test]
fn details_with_quotes_and_control_characters_are_valid_json() -> TestResult {
    tokio::runtime::Runtime::new()?.block_on(async {
        let account = support::bootstrap_account().await?;
        let pool = account.pool.clone();
        let audit = Arc::new(RecordingAudit::default());
        let vaults = VaultServiceImpl::new(
            SqlxVaultRepository::new(pool.clone()),
            SqlxVaultRepository::new(pool.clone()),
            SqlxUserRepository::new(pool.clone()),
            Arc::clone(&audit),
            support::fast_crypto(),
        );
        let secrets = SecretServiceImpl::new(
            SqlxSecretRepository::new(pool.clone()),
            support::fast_crypto(),
            Arc::clone(&audit),
        );

        let vault = vaults
            .create_vault(
                account.user_id,
                TRICKY,
                SecretBox::new(Box::new(account.account_key.clone())),
            )
            .await?;
        let vault_key = [7_u8; 32];
        let vault_id =
            support::create_vault(&pool, account.user_id, &account.account_key, &vault_key).await?;
        let item = secrets
            .create_secret(
                vault_id,
                SecretType::Password,
                Some(TRICKY.to_string()),
                None,
                None,
                None,
                support::secret("synthetic-password-161"),
                SecretBox::new(Box::new(vault_key.to_vec())),
            )
            .await?;
        secrets
            .record_viewed(item.id, Some(account.user_id), Some(TRICKY))
            .await?;
        secrets
            .record_field_copy(item.id, Some(account.user_id), Some(TRICKY), "totp")
            .await?;

        let details = audit
            .details
            .lock()
            .map_err(|_| "audit lock poisoned")?
            .clone();
        let expected = [
            (AuditAction::VaultCreated, "name"),
            (AuditAction::SecretCreated, "title"),
            (AuditAction::SecretViewed, "title"),
            (AuditAction::SecretFieldCopied, "title"),
        ];
        for (action, field) in expected {
            let (_, detail) = details
                .iter()
                .find(|(recorded, _)| *recorded == action)
                .ok_or_else(|| format!("{action:?} not recorded"))?;
            let raw = detail.as_deref().ok_or("detail missing")?;
            let parsed: Value = serde_json::from_str(raw)
                .map_err(|error| format!("{action:?} detail is not JSON: {error}"))?;
            assert_eq!(parsed[field], TRICKY, "{action:?} keeps the exact value");
        }
        assert_eq!(vault.name, TRICKY);
        let copied = details
            .iter()
            .find(|(action, _)| *action == AuditAction::SecretFieldCopied)
            .and_then(|(_, detail)| detail.as_deref())
            .ok_or("copy detail missing")?;
        assert_eq!(serde_json::from_str::<Value>(copied)?["field"], "totp");
        Ok(())
    })
}
