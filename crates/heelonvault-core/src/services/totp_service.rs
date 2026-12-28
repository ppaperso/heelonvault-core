use std::collections::HashMap;
use std::sync::Mutex;

use image::ImageFormat;
use qrcode::QrCode;
use secrecy::{ExposeSecret, SecretBox};
use sqlx::{Row, SqlitePool};
use totp_rs::{Algorithm, Builder, Secret, Totp};
use uuid::Uuid;

use crate::errors::{AccessDeniedReason, AppError};
use crate::services::aad::{
    AadContext, UnboundLayout, is_bound, open_blob, open_unbound_blob, seal_blob,
};
use crate::services::auth_service::{AuthService, decode_password_envelope};
use crate::services::crypto_service::CryptoService;

const TOTP_DIGITS: usize = 6;
const TOTP_STEP: u64 = 30;
const TOTP_SKEW: u8 = 1;
const TOTP_REPLAY_TTL_SECS: i64 = (TOTP_STEP as i64) * 3;

#[derive(Clone)]
pub struct TotpSetupPayload {
    pub base32_secret: String,
    pub otpauth_url: String,
    pub qr_png: Vec<u8>,
}

impl std::fmt::Debug for TotpSetupPayload {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("TotpSetupPayload")
            .field("base32_secret", &"[REDACTED]")
            .field("otpauth_url", &"[REDACTED]")
            .field("qr_png_len", &self.qr_png.len())
            .finish()
    }
}

#[trait_variant::make(TotpService: Send)]
pub trait LocalTotpService {
    async fn is_totp_enabled_for_user_id(&self, user_id: Uuid) -> Result<bool, AppError>;
    async fn is_totp_enabled_for_username(&self, username: &str) -> Result<bool, AppError>;
    fn create_setup_payload(&self, account_name: &str) -> Result<TotpSetupPayload, AppError>;
    fn verify_setup_code(
        &self,
        account_name: &str,
        base32_secret: &str,
        code: &str,
    ) -> Result<bool, AppError>;
    /// `account_key` is the session key: the TOTP secret is stored encrypted under it.
    async fn enable_totp(
        &self,
        user_id: Uuid,
        username: &str,
        account_key: &SecretBox<Vec<u8>>,
        base32_secret: &str,
        code: &str,
    ) -> Result<(), AppError>;
    async fn disable_totp(&self, user_id: Uuid) -> Result<(), AppError>;
    async fn verify_login_totp(
        &self,
        username: &str,
        password: SecretBox<Vec<u8>>,
        code: &str,
    ) -> Result<bool, AppError>;
}

pub struct SqliteTotpService<TAuth, TCrypto>
where
    TAuth: AuthService + Send + Sync,
    TCrypto: CryptoService + Send + Sync,
{
    pool: SqlitePool,
    auth_service: std::sync::Arc<TAuth>,
    crypto_service: TCrypto,
    issuer: String,
    replay_guard: Mutex<HashMap<String, i64>>,
}

impl<TAuth, TCrypto> SqliteTotpService<TAuth, TCrypto>
where
    TAuth: AuthService + Send + Sync,
    TCrypto: CryptoService + Send + Sync,
{
    pub fn new(
        pool: SqlitePool,
        auth_service: std::sync::Arc<TAuth>,
        crypto_service: TCrypto,
        issuer: impl Into<String>,
    ) -> Self {
        Self {
            pool,
            auth_service,
            crypto_service,
            issuer: issuer.into(),
            replay_guard: Mutex::new(HashMap::new()),
        }
    }

    fn replay_key(username: &str, code: &str) -> String {
        format!("{username}:{code}")
    }

    fn reject_replay_and_record(
        &self,
        username: &str,
        code: &str,
        now_ts: i64,
    ) -> Result<bool, AppError> {
        let mut guard = self.replay_guard.lock().map_err(|_| AppError::Internal)?;

        guard.retain(|_, expires_at| *expires_at > now_ts);

        let key = Self::replay_key(username, code);
        if guard.contains_key(&key) {
            return Ok(false);
        }

        guard.insert(key, now_ts + TOTP_REPLAY_TTL_SECS);
        Ok(true)
    }

    fn build_totp(&self, account_name: &str, base32_secret: &str) -> Result<Totp, AppError> {
        let secret = Secret::try_from_base32(base32_secret)
            .map_err(|error| AppError::Validation(format!("invalid TOTP secret: {error}")))?;

        Builder::new()
            .with_algorithm(Algorithm::SHA1)
            .with_digits(TOTP_DIGITS as u8)
            .with_skew(TOTP_SKEW as u16)
            .with_step_duration(TOTP_STEP)
            .with_secret(secret)
            .with_issuer(Some(self.issuer.clone()))
            .with_account_name(account_name.to_string())
            .build()
            .map_err(|error| AppError::Validation(format!("invalid TOTP setup: {error}")))
    }

    fn is_valid_totp_code(code: &str) -> bool {
        code.len() == TOTP_DIGITS && code.chars().all(|character| character.is_ascii_digit())
    }

    async fn load_totp_secret_by_username(
        &self,
        username: &str,
    ) -> Result<Option<(Uuid, SecretBox<Vec<u8>>)>, AppError> {
        let row_opt = sqlx::query("SELECT id, totp_secret FROM users WHERE username = ?1")
            .bind(username)
            .fetch_optional(&self.pool)
            .await?;

        match row_opt {
            Some(row) => {
                let bytes: Option<Vec<u8>> = row.try_get("totp_secret")?;
                let id: String = row.try_get("id")?;
                let user_id = Uuid::parse_str(&id)
                    .map_err(|err| AppError::Storage(format!("parse user id: {err}")))?;
                Ok(bytes.map(|value| (user_id, SecretBox::new(Box::new(value)))))
            }
            None => Ok(None),
        }
    }

    async fn load_totp_secret_by_user_id(
        &self,
        user_id: Uuid,
    ) -> Result<Option<SecretBox<Vec<u8>>>, AppError> {
        let row_opt = sqlx::query("SELECT totp_secret FROM users WHERE id = ?1")
            .bind(user_id.to_string())
            .fetch_optional(&self.pool)
            .await?;

        match row_opt {
            Some(row) => {
                let bytes: Option<Vec<u8>> = row.try_get("totp_secret")?;
                Ok(bytes.map(|value| SecretBox::new(Box::new(value))))
            }
            None => Ok(None),
        }
    }
}

impl<TAuth, TCrypto> TotpService for SqliteTotpService<TAuth, TCrypto>
where
    TAuth: AuthService + Send + Sync,
    TCrypto: CryptoService + Send + Sync,
{
    async fn is_totp_enabled_for_user_id(&self, user_id: Uuid) -> Result<bool, AppError> {
        Ok(self.load_totp_secret_by_user_id(user_id).await?.is_some())
    }

    async fn is_totp_enabled_for_username(&self, username: &str) -> Result<bool, AppError> {
        Ok(self.load_totp_secret_by_username(username).await?.is_some())
    }

    fn create_setup_payload(&self, account_name: &str) -> Result<TotpSetupPayload, AppError> {
        if account_name.trim().is_empty() {
            return Err(AppError::Validation(
                "account name is required for TOTP setup".to_string(),
            ));
        }

        let secret = Secret::generate();
        let base32_secret = secret.to_base32();
        let totp = self.build_totp(account_name, &base32_secret)?;
        let otpauth_url = totp.to_url().map_err(|error| {
            AppError::Validation(format!("failed to generate TOTP URL: {error}"))
        })?;

        let qr_code = QrCode::new(otpauth_url.as_bytes())
            .map_err(|error| AppError::Validation(format!("failed to generate QR: {error}")))?;
        let img = qr_code
            .render::<image::Luma<u8>>()
            .min_dimensions(200, 200)
            .build();
        let mut qr_png: Vec<u8> = Vec::new();
        img.write_to(&mut std::io::Cursor::new(&mut qr_png), ImageFormat::Png)
            .map_err(|error| {
                AppError::Validation(format!("failed to encode QR as PNG: {error}"))
            })?;

        Ok(TotpSetupPayload {
            base32_secret,
            otpauth_url,
            qr_png,
        })
    }

    fn verify_setup_code(
        &self,
        account_name: &str,
        base32_secret: &str,
        code: &str,
    ) -> Result<bool, AppError> {
        if !Self::is_valid_totp_code(code) {
            return Ok(false);
        }

        let totp = self.build_totp(account_name, base32_secret)?;
        Ok(totp.check_current(code).is_some())
    }

    async fn enable_totp(
        &self,
        user_id: Uuid,
        username: &str,
        account_key: &SecretBox<Vec<u8>>,
        base32_secret: &str,
        code: &str,
    ) -> Result<(), AppError> {
        if username.trim().is_empty() {
            return Err(AppError::Validation(
                "username must not be empty".to_string(),
            ));
        }

        let is_code_valid = TotpService::verify_setup_code(self, username, base32_secret, code)?;
        if !is_code_valid {
            return Err(AppError::Authorization(AccessDeniedReason::InvalidTotpCode));
        }

        let envelope = seal_blob(
            &self.crypto_service,
            account_key,
            &SecretBox::new(Box::new(base32_secret.as_bytes().to_vec())),
            &AadContext::totp_secret(user_id),
        )
        .await?;

        let result = sqlx::query("UPDATE users SET totp_secret = ?1 WHERE id = ?2")
            .bind(envelope.expose_secret().as_slice())
            .bind(user_id.to_string())
            .execute(&self.pool)
            .await?;

        if result.rows_affected() == 0 {
            return Err(AppError::Storage(
                "user not found for TOTP activation".to_string(),
            ));
        }

        Ok(())
    }

    async fn disable_totp(&self, user_id: Uuid) -> Result<(), AppError> {
        let result = sqlx::query("UPDATE users SET totp_secret = NULL WHERE id = ?1")
            .bind(user_id.to_string())
            .execute(&self.pool)
            .await?;

        if result.rows_affected() == 0 {
            return Err(AppError::Storage(
                "user not found for TOTP deactivation".to_string(),
            ));
        }

        Ok(())
    }

    async fn verify_login_totp(
        &self,
        username: &str,
        password: SecretBox<Vec<u8>>,
        code: &str,
    ) -> Result<bool, AppError> {
        if !Self::is_valid_totp_code(code) {
            return Ok(false);
        }

        let encrypted_secret_opt = self.load_totp_secret_by_username(username).await?;
        let Some((user_id, encrypted_secret)) = encrypted_secret_opt else {
            return Ok(true);
        };

        let key_opt = self
            .auth_service
            .derive_key_if_valid(username, password)
            .await?;
        let Some(key) = key_opt else {
            return Ok(false);
        };

        // The second factor is checked before the login binds the records of an account that
        // predates the binding. Its password envelope tells whether that was done: from then
        // on, a secret that is not bound to this account is refused.
        let account =
            decode_password_envelope(&self.auth_service.get_password_envelope(username).await?)?;
        let blob = encrypted_secret.expose_secret();
        let opened = if account.requires_bound_records() || is_bound(blob) {
            let aad = AadContext::totp_secret(user_id);
            open_blob(&self.crypto_service, &key, blob, &aad).await
        } else {
            let layout = UnboundLayout::NonceCiphertext;
            open_unbound_blob(&self.crypto_service, &key, blob, layout).await
        };
        let decrypted = match opened {
            Ok(value) => value,
            Err(error) => {
                tracing::error!(
                    error = %error,
                    "TOTP secret decryption failed; rejecting login code"
                );
                return Ok(false);
            }
        };
        let base32_secret = String::from_utf8(decrypted.expose_secret().clone())
            .map_err(|_| AppError::Validation("invalid decrypted TOTP secret".to_string()))?;

        let totp = self.build_totp(username, &base32_secret)?;
        let is_valid = totp.check_current(code).is_some();

        if !is_valid {
            return Ok(false);
        }

        let now_ts = time::OffsetDateTime::now_utc().unix_timestamp();
        self.reject_replay_and_record(username, code, now_ts)
    }
}
