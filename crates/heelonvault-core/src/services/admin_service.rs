use secrecy::{ExposeSecret, SecretBox, SecretString};
use tracing::info;
use uuid::Uuid;

use crate::errors::AppError;
use crate::models::UserRole;
use crate::repositories::user_repository::{UserKeyMaterialRepository, UserRepository};
use crate::services::account_key::{generate_account_key, seal_with_recovery_phrase};
use crate::services::auth_service::{AuthService, encode_password_envelope, wrap_account_key};
use crate::services::crypto_service::CryptoService;

/// Result of a successful first-admin bootstrap.
pub struct BootstrapResult {
    pub user_id: Uuid,
    pub username: String,
    pub master_key: SecretBox<Vec<u8>>,
    pub recovery_phrase: SecretString,
}

// ── bootstrap ───────────────────────────────────────────────────────────────

/// Bootstrap the very first admin account with the recovery phrase that was already
/// generated and shown to the user. The caller must pass the exact phrase the user
/// wrote down — never a freshly generated one, or backups become unrecoverable.
///
/// Atomically checks that no users exist yet. Fails with [`AppError::Conflict`] if any
/// user already exists.
pub async fn bootstrap_first_admin_with_recovery(
    user_repo: &(impl UserRepository + UserKeyMaterialRepository),
    auth_service: &impl AuthService,
    backup_service: &impl crate::services::backup_service::BackupService,
    crypto_service: &(impl CryptoService + Sync),
    username: &str,
    password: SecretBox<Vec<u8>>,
    recovery_phrase: SecretString,
) -> Result<BootstrapResult, AppError> {
    // Atomic guard: refuse if any user already exists.
    if !user_repo.list_all().await?.is_empty() {
        return Err(AppError::Conflict(
            "vault already initialized; use the login form to access your account".to_string(),
        ));
    }

    let trimmed = username.trim();
    if trimmed.is_empty() {
        return Err(AppError::Validation(
            "username must not be empty".to_string(),
        ));
    }
    let password_text = std::str::from_utf8(password.expose_secret().as_slice())
        .map(|text| SecretString::new(text.into()))
        .map_err(|_| AppError::Validation("password must be valid utf-8".to_string()))?;

    // A single account from the start: its vault keys go under a random account key, stored
    // only encrypted, under the password and under the recovery phrase.
    // Both envelopes are bound to the account id, chosen first.
    let user_id = Uuid::new_v4();
    let account_key = generate_account_key()?;
    let envelope = encode_password_envelope(
        &wrap_account_key(crypto_service, user_id, &password_text, &account_key).await?,
    );
    auth_service
        .upsert_password_envelope(
            trimmed,
            user_id,
            SecretBox::new(Box::new(envelope.expose_secret().clone())),
        )
        .await?;

    user_repo
        .create_user_db(user_id, trimmed, &UserRole::Admin)
        .await?;
    user_repo
        .update_password_envelope(user_id, envelope)
        .await?;
    user_repo
        .set_recovery_key_envelope(
            user_id,
            seal_with_recovery_phrase(crypto_service, user_id, &recovery_phrase, &account_key)
                .await?,
        )
        .await?;

    // Verifier used to gate exports; the phrase must be re-typed by the user.
    let verifier = backup_service.build_recovery_verifier(&recovery_phrase)?;
    user_repo.set_recovery_verifier(user_id, verifier).await?;

    info!(user_id = %user_id, username = trimmed, "bootstrap: first admin account created with an account key");
    Ok(BootstrapResult {
        user_id,
        username: trimmed.to_string(),
        master_key: account_key,
        recovery_phrase,
    })
}

// ── helpers exposed to other layers ─────────────────────────────────────────

impl UserRole {
    pub fn to_db_str(&self) -> &'static str {
        match self {
            UserRole::Admin => "admin",
            UserRole::User => "user",
        }
    }
}
