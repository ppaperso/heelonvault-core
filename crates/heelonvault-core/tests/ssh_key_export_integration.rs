//! Exported SSH key pairs survive the real save path: the private key read
//! back from the vault lands on disk intact (still opening with its
//! passphrase), the public line from the stored metadata rides along,
//! permissions are set from creation, and a second export is refused instead
//! of overwriting.
//!
//! Synthetic data on a migrated temporary database and a tempdir only.

mod support;

use std::sync::Arc;

use heelonvault_core::models::SecretType;
use heelonvault_core::repositories::secret_repository::SqlxSecretRepository;
use heelonvault_core::services::aad::SecretRef;
use heelonvault_core::services::audit_log_service::NoOpAuditLogService;
use heelonvault_core::services::secret_service::{SecretService, SecretServiceImpl};
use heelonvault_core::services::ssh_key_export::{
    self, ExportRejection, SshKeyExportError, SshKeyMaterial,
};
use heelonvault_core::services::ssh_key_generate::{self, SshKeyAlgorithm};
use heelonvault_core::services::ssh_key_verify::{self, PassphraseCheck};
use heelonvault_core::services::ssh_passphrase::{self, PassphraseChange};
use secrecy::{ExposeSecret, SecretBox};
use uuid::Uuid;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const PASSPHRASE: &str = "synthetic-export-passphrase";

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
fn an_exported_pair_survives_the_save_path() -> TestResult {
    tokio::runtime::Runtime::new()?.block_on(async {
        let account = support::bootstrap_account().await?;
        let pool = account.pool.clone();
        let vault_key_bytes = [7_u8; 32];
        let vault = support::create_vault(
            &pool,
            account.user_id,
            &account.account_key,
            &vault_key_bytes,
        )
        .await?;
        let secrets = SecretServiceImpl::new(
            SqlxSecretRepository::new(pool.clone()),
            support::fast_crypto(),
            Arc::new(NoOpAuditLogService),
        );
        let crypto = support::fast_crypto();
        let vault_key = || key(&vault_key_bytes);

        // Generate and save through the real path, like the editor does.
        let pair = ssh_key_generate::generate_keypair(
            SshKeyAlgorithm::Ed25519,
            Some(PASSPHRASE),
            Some("alice@laptop"),
        )?;
        let secret_id = Uuid::new_v4();
        let metadata = ssh_passphrase::apply_change(
            &crypto,
            &vault_key(),
            SecretRef::new(secret_id, vault),
            Some(format!(r#"{{"ssh_public_key":"{}"}}"#, pair.public_key())),
            None,
            PassphraseChange::Set(zeroize::Zeroizing::new(PASSPHRASE.to_string())),
        )
        .await?
        .ok_or("sealed metadata")?;
        secrets
            .create_secret_with_id(
                secret_id,
                vault,
                SecretType::SshKey,
                Some("exported".to_string()),
                Some(metadata),
                None,
                None,
                SecretBox::new(Box::new(pair.private_key().as_bytes().to_vec())),
                vault_key(),
            )
            .await?;

        // Read back what the export action uses: the decrypted private key
        // and the public line from the stored metadata.
        let loaded = secrets.get_secret(secret_id, vault_key()).await?;
        let private_text = String::from_utf8(loaded.secret_value.expose_secret().clone())?;
        let stored = metadata_of(&pool, secret_id).await?;
        let parsed: serde_json::Value = serde_json::from_str(&stored)?;
        let public_line = parsed
            .get("ssh_public_key")
            .and_then(serde_json::Value::as_str)
            .ok_or("public key line")?
            .to_string();

        // Export to a fresh directory, under the name derived from the title.
        let temp = tempfile::tempdir()?;
        let directory = temp.path().join(".ssh");
        let file_name = ssh_key_export::sanitize_file_name("exported");
        let material = SshKeyMaterial::new(&private_text, Some(&public_line));
        let report = ssh_key_export::export_keypair(&directory, &file_name, &material)?;

        // The files hold exactly what the vault held. The generated PEM
        // already ends with a newline, so the export adds none.
        let private_on_disk = std::fs::read_to_string(&report.private_key_path)?;
        assert_eq!(private_on_disk, private_text);
        let public_path = report.public_key_path.as_ref().ok_or("public path")?;
        let public_on_disk = std::fs::read_to_string(public_path)?;
        assert_eq!(public_on_disk, format!("{public_line}\n"));

        // The exported private key still opens with its passphrase.
        assert_eq!(
            ssh_key_verify::check_passphrase(&private_on_disk, PASSPHRASE),
            PassphraseCheck::Verified
        );

        #[cfg(unix)]
        {
            assert_eq!(support::mode(&report.private_key_path)?, 0o600);
            assert_eq!(support::mode(public_path)?, 0o644);
            assert_eq!(support::mode(&directory)?, 0o700);
        }

        // A second export is refused, never an overwrite.
        assert!(matches!(
            ssh_key_export::export_keypair(&directory, &file_name, &material),
            Err(SshKeyExportError::Rejected(ExportRejection::AlreadyExists))
        ));
        Ok(())
    })
}

#[test]
fn an_export_without_a_public_key_writes_only_the_private_file() -> TestResult {
    tokio::runtime::Runtime::new()?.block_on(async {
        let account = support::bootstrap_account().await?;
        let pool = account.pool.clone();
        let vault_key_bytes = [8_u8; 32];
        let vault = support::create_vault(
            &pool,
            account.user_id,
            &account.account_key,
            &vault_key_bytes,
        )
        .await?;
        let secrets = SecretServiceImpl::new(
            SqlxSecretRepository::new(pool.clone()),
            support::fast_crypto(),
            Arc::new(NoOpAuditLogService),
        );
        let vault_key = || key(&vault_key_bytes);

        let pair = ssh_key_generate::generate_keypair(SshKeyAlgorithm::Ed25519, None, None)?;
        let secret_id = Uuid::new_v4();
        secrets
            .create_secret_with_id(
                secret_id,
                vault,
                SecretType::SshKey,
                Some("clear export".to_string()),
                None,
                None,
                None,
                SecretBox::new(Box::new(pair.private_key().as_bytes().to_vec())),
                vault_key(),
            )
            .await?;

        let loaded = secrets.get_secret(secret_id, vault_key()).await?;
        let private_text = String::from_utf8(loaded.secret_value.expose_secret().clone())?;
        let temp = tempfile::tempdir()?;
        let material = SshKeyMaterial::new(&private_text, None);
        let report = ssh_key_export::export_keypair(temp.path(), "id_ed25519", &material)?;

        assert_eq!(report.public_key_path, None);
        assert!(!temp.path().join("id_ed25519.pub").exists());
        let on_disk = std::fs::read_to_string(&report.private_key_path)?;
        assert_eq!(on_disk, private_text);
        Ok(())
    })
}
