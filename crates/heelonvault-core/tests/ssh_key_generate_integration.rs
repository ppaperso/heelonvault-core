//! Generated SSH key pairs survive the real save path: the private key stays intact, the
//! passphrase is sealed under the vault key (never in clear metadata) and still opens the key,
//! and the public line keeps its comment.
//!
//! Synthetic data on a migrated temporary database only.

mod support;

use std::sync::Arc;

use heelonvault_core::models::SecretType;
use heelonvault_core::repositories::secret_repository::SqlxSecretRepository;
use heelonvault_core::services::aad::SecretRef;
use heelonvault_core::services::audit_log_service::NoOpAuditLogService;
use heelonvault_core::services::secret_service::{SecretService, SecretServiceImpl};
use heelonvault_core::services::ssh_key_generate::{self, SshKeyAlgorithm};
use heelonvault_core::services::ssh_key_verify::{self, PassphraseCheck};
use heelonvault_core::services::ssh_passphrase::{self, PassphraseChange};
use secrecy::{ExposeSecret, SecretBox};
use uuid::Uuid;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const PASSPHRASE: &str = "synthetic-generated-passphrase-179";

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
fn a_generated_pair_survives_the_save_path() -> TestResult {
    tokio::runtime::Runtime::new()?.block_on(async {
        let account = support::bootstrap_account().await?;
        let pool = account.pool.clone();
        let vault_key_bytes = [5_u8; 32];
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

        // Generate with a passphrase and a comment, like the editor dialog does.
        let pair = ssh_key_generate::generate_keypair(
            SshKeyAlgorithm::Ed25519,
            Some(PASSPHRASE),
            Some("alice@laptop"),
        )?;

        // Save through the real path: the public line rides in the metadata, the passphrase
        // is sealed under the vault key, bound to the secret id chosen first.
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
                Some("generated".to_string()),
                Some(metadata),
                None,
                None,
                SecretBox::new(Box::new(pair.private_key().as_bytes().to_vec())),
                vault_key(),
            )
            .await?;

        // Read back: the private key is intact and still opens with its passphrase.
        let loaded = secrets.get_secret(secret_id, vault_key()).await?;
        let private_text = String::from_utf8(loaded.secret_value.expose_secret().clone())?;
        assert_eq!(private_text, pair.private_key().as_str());
        assert_eq!(
            ssh_key_verify::check_passphrase(&private_text, PASSPHRASE),
            PassphraseCheck::Verified
        );
        assert_eq!(
            ssh_key_verify::check_passphrase(&private_text, "wrong passphrase"),
            PassphraseCheck::Mismatch
        );

        // The public line kept its comment, and the passphrase never sits in clear metadata.
        let stored = metadata_of(&pool, secret_id).await?;
        assert!(stored.contains("alice@laptop"));
        assert!(!stored.contains(PASSPHRASE));

        // The sealed passphrase opens and matches the one that encrypts the key.
        let opened = ssh_passphrase::open_from_metadata(
            &crypto,
            &vault_key(),
            SecretRef::new(secret_id, vault),
            Some(&stored),
        )
        .await?;
        assert_eq!(opened.as_deref().map(String::as_str), Some(PASSPHRASE));
        Ok(())
    })
}

#[test]
fn an_unencrypted_generated_pair_saves_without_a_passphrase() -> TestResult {
    tokio::runtime::Runtime::new()?.block_on(async {
        let account = support::bootstrap_account().await?;
        let pool = account.pool.clone();
        let vault_key_bytes = [6_u8; 32];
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
                Some("generated clear".to_string()),
                Some(format!(r#"{{"ssh_public_key":"{}"}}"#, pair.public_key())),
                None,
                None,
                SecretBox::new(Box::new(pair.private_key().as_bytes().to_vec())),
                vault_key(),
            )
            .await?;

        let loaded = secrets.get_secret(secret_id, vault_key()).await?;
        let private_text = String::from_utf8(loaded.secret_value.expose_secret().clone())?;
        assert_eq!(
            ssh_key_verify::check_passphrase(&private_text, "anything"),
            PassphraseCheck::NotEncrypted
        );
        let stored = metadata_of(&pool, secret_id).await?;
        assert!(!stored.contains(ssh_passphrase::SEALED_METADATA_KEY));
        Ok(())
    })
}
