use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use secrecy::{ExposeSecret, SecretBox, SecretString};
use subtle::ConstantTimeEq;
use uuid::Uuid;

use crate::errors::{AccessDeniedReason, AppError};
use crate::services::aad::{
    AadContext, UnboundLayout, is_bound, open_blob, open_unbound_blob, seal_blob,
};
use crate::services::crypto_service::{CryptoService, NONCE_LEN};

const LEGACY_ENVELOPE_VERSION: u8 = 1;
const UNBOUND_ACCOUNT_KEY_ENVELOPE_VERSION: u8 = 2;
const ACCOUNT_KEY_ENVELOPE_VERSION: u8 = 3;
const ENVELOPE_HEADER_LEN: usize = 5;

/// Content of `users.password_envelope`: `version || salt_len || body_len || salt || body`.
pub enum PasswordEnvelope {
    /// v1: the body is the Argon2id output itself, which also wraps the vault keys, so the
    /// database alone opens them. Kept to migrate, and for multi-account vaults.
    Legacy {
        salt: SecretBox<Vec<u8>>,
        master_key: SecretBox<Vec<u8>>,
    },
    /// v2: the body is the account key, encrypted under the Argon2id output but not bound to
    /// the account. Only read, to move the account to v3 at its next login.
    UnboundAccountKey {
        salt: SecretBox<Vec<u8>>,
        wrapped_account_key: SecretBox<Vec<u8>>,
    },
    /// v3: as v2, with every encrypted value of the account bound to its record, this one
    /// included (see `services::aad`). Written only once the others are, so a value that is
    /// not bound is refused for such an account.
    AccountKey {
        salt: SecretBox<Vec<u8>>,
        wrapped_account_key: SecretBox<Vec<u8>>,
    },
}

impl PasswordEnvelope {
    /// The envelope holds an account key (v2 or v3), not the legacy master key.
    pub fn is_account_key(&self) -> bool {
        match self {
            Self::Legacy { .. } => false,
            Self::UnboundAccountKey { .. } | Self::AccountKey { .. } => true,
        }
    }

    /// Every encrypted value of the account must be bound to its record.
    pub fn requires_bound_records(&self) -> bool {
        matches!(self, Self::AccountKey { .. })
    }
}

pub fn encode_password_envelope(envelope: &PasswordEnvelope) -> SecretBox<Vec<u8>> {
    let (version, salt, body) = match envelope {
        PasswordEnvelope::Legacy { salt, master_key } => {
            (LEGACY_ENVELOPE_VERSION, salt, master_key)
        }
        PasswordEnvelope::UnboundAccountKey {
            salt,
            wrapped_account_key,
        } => (
            UNBOUND_ACCOUNT_KEY_ENVELOPE_VERSION,
            salt,
            wrapped_account_key,
        ),
        PasswordEnvelope::AccountKey {
            salt,
            wrapped_account_key,
        } => (ACCOUNT_KEY_ENVELOPE_VERSION, salt, wrapped_account_key),
    };

    let body = body.expose_secret();
    let salt = salt.expose_secret();
    let mut bytes = Vec::with_capacity(ENVELOPE_HEADER_LEN + salt.len() + body.len());
    bytes.push(version);
    bytes.extend_from_slice(&(salt.len() as u16).to_be_bytes());
    bytes.extend_from_slice(&(body.len() as u16).to_be_bytes());
    bytes.extend_from_slice(salt);
    bytes.extend_from_slice(body.as_slice());
    SecretBox::new(Box::new(bytes))
}

pub fn decode_password_envelope(
    envelope: &SecretBox<Vec<u8>>,
) -> Result<PasswordEnvelope, AppError> {
    let bytes = envelope.expose_secret().as_slice();
    if bytes.len() < ENVELOPE_HEADER_LEN {
        return Err(AppError::Validation(
            "invalid password envelope: too short".to_string(),
        ));
    }

    let salt_len = u16::from_be_bytes([bytes[1], bytes[2]]) as usize;
    let body_len = u16::from_be_bytes([bytes[3], bytes[4]]) as usize;
    if salt_len == 0 || body_len == 0 || bytes.len() != ENVELOPE_HEADER_LEN + salt_len + body_len {
        return Err(AppError::Validation(
            "invalid password envelope: malformed payload".to_string(),
        ));
    }

    let body_start = ENVELOPE_HEADER_LEN + salt_len;
    let salt = SecretBox::new(Box::new(bytes[ENVELOPE_HEADER_LEN..body_start].to_vec()));
    let body = &bytes[body_start..];
    let well_formed = match bytes[0] {
        UNBOUND_ACCOUNT_KEY_ENVELOPE_VERSION => body.len() > NONCE_LEN,
        ACCOUNT_KEY_ENVELOPE_VERSION => is_bound(body),
        _ => true,
    };
    if !well_formed {
        return Err(AppError::Validation(
            "invalid password envelope: malformed payload".to_string(),
        ));
    }
    let body = SecretBox::new(Box::new(body.to_vec()));

    match bytes[0] {
        LEGACY_ENVELOPE_VERSION => Ok(PasswordEnvelope::Legacy {
            salt,
            master_key: body,
        }),
        UNBOUND_ACCOUNT_KEY_ENVELOPE_VERSION => Ok(PasswordEnvelope::UnboundAccountKey {
            salt,
            wrapped_account_key: body,
        }),
        ACCOUNT_KEY_ENVELOPE_VERSION => Ok(PasswordEnvelope::AccountKey {
            salt,
            wrapped_account_key: body,
        }),
        _ => Err(AppError::Validation(
            "invalid password envelope: unsupported version".to_string(),
        )),
    }
}

/// Encrypts the account key of `user_id` under a key derived from `password` with a fresh salt.
/// Store the result only once every other encrypted value of the account is bound to its record.
pub async fn wrap_account_key<C>(
    crypto: &C,
    user_id: Uuid,
    password: &SecretString,
    account_key: &SecretBox<Vec<u8>>,
) -> Result<PasswordEnvelope, AppError>
where
    C: CryptoService + Send + Sync,
{
    let salt = crypto.generate_kdf_salt().await?;
    let kek = crypto.derive_key(password, &salt).await?;
    let wrapped_account_key = seal_blob(
        crypto,
        &kek,
        account_key,
        &AadContext::password_envelope(user_id),
    )
    .await?;
    Ok(PasswordEnvelope::AccountKey {
        salt,
        wrapped_account_key,
    })
}

async fn unlock_legacy<C>(
    crypto: &C,
    salt: &SecretBox<Vec<u8>>,
    master_key: &SecretBox<Vec<u8>>,
    password: &SecretString,
) -> Result<Option<SecretBox<Vec<u8>>>, AppError>
where
    C: CryptoService + Send + Sync,
{
    let derived = crypto.derive_key(password, salt).await?;
    let matches = derived
        .expose_secret()
        .as_slice()
        .ct_eq(master_key.expose_secret().as_slice());
    Ok(bool::from(matches).then_some(derived))
}

/// The key `password` opens for `user_id`: the account key (v2, v3) or the legacy master key
/// (v1). The envelope version alone decides how it is read.
pub async fn unlock_password_envelope<C>(
    crypto: &C,
    user_id: Uuid,
    envelope: &PasswordEnvelope,
    password: &SecretString,
) -> Result<Option<SecretBox<Vec<u8>>>, AppError>
where
    C: CryptoService + Send + Sync,
{
    match envelope {
        PasswordEnvelope::Legacy { salt, master_key } => {
            unlock_legacy(crypto, salt, master_key, password).await
        }
        PasswordEnvelope::UnboundAccountKey {
            salt,
            wrapped_account_key,
        } => {
            let kek = crypto.derive_key(password, salt).await?;
            Ok(open_unbound_blob(
                crypto,
                &kek,
                wrapped_account_key.expose_secret(),
                UnboundLayout::NonceCiphertext,
            )
            .await
            .ok())
        }
        PasswordEnvelope::AccountKey {
            salt,
            wrapped_account_key,
        } => {
            let kek = crypto.derive_key(password, salt).await?;
            Ok(open_blob(
                crypto,
                &kek,
                wrapped_account_key.expose_secret(),
                &AadContext::password_envelope(user_id),
            )
            .await
            .ok())
        }
    }
}

#[trait_variant::make(AuthService: Send)]
pub trait LocalAuthService {
    async fn create_user(
        &self,
        username: &str,
        password: SecretBox<Vec<u8>>,
    ) -> Result<(), AppError>;
    async fn verify_password(
        &self,
        username: &str,
        password: SecretBox<Vec<u8>>,
    ) -> Result<bool, AppError>;
    async fn derive_key_if_valid(
        &self,
        username: &str,
        password: SecretBox<Vec<u8>>,
    ) -> Result<Option<SecretBox<Vec<u8>>>, AppError>;
    async fn change_password(
        &self,
        username: &str,
        current_password: SecretBox<Vec<u8>>,
        new_password: SecretBox<Vec<u8>>,
    ) -> Result<(), AppError>;
    /// Loads the credentials of `user_id`, whose account key envelope is bound to that id.
    async fn upsert_password_envelope(
        &self,
        username: &str,
        user_id: Uuid,
        password_envelope: SecretBox<Vec<u8>>,
    ) -> Result<(), AppError>;
    async fn get_password_envelope(&self, username: &str) -> Result<SecretBox<Vec<u8>>, AppError>;
    fn signal_shutdown(&self);
}

struct StoredCredentials {
    /// `None` for credentials made by `create_user`, whose legacy envelope needs no context.
    user_id: Option<Uuid>,
    /// Encoded password envelope.
    envelope: SecretBox<Vec<u8>>,
}

pub struct AuthServiceImpl<TCrypto>
where
    TCrypto: CryptoService + Send + Sync,
{
    crypto_service: TCrypto,
    shutdown_in_progress: AtomicBool,
    /// Credentials by username.
    credentials: Mutex<HashMap<String, StoredCredentials>>,
}

impl<TCrypto> AuthServiceImpl<TCrypto>
where
    TCrypto: CryptoService + Send + Sync,
{
    pub fn new(crypto_service: TCrypto) -> Self {
        Self {
            crypto_service,
            shutdown_in_progress: AtomicBool::new(false),
            credentials: Mutex::new(HashMap::new()),
        }
    }

    fn ensure_not_shutting_down(&self) -> Result<(), AppError> {
        if self.shutdown_in_progress.load(Ordering::SeqCst) {
            return Err(AppError::ShutdownInProgress);
        }
        Ok(())
    }

    fn password_to_secret_string(password: &SecretBox<Vec<u8>>) -> Result<SecretString, AppError> {
        let password_text = std::str::from_utf8(password.expose_secret().as_slice())
            .map_err(|_| AppError::Validation("password must be valid utf-8".to_string()))?;
        Ok(SecretString::new(password_text.to_owned().into_boxed_str()))
    }

    fn stored_credentials(
        &self,
        username: &str,
    ) -> Result<Option<(Option<Uuid>, PasswordEnvelope)>, AppError> {
        let credentials = self.credentials.lock().map_err(|_| AppError::Internal)?;
        credentials
            .get(username)
            .map(|stored| Ok((stored.user_id, decode_password_envelope(&stored.envelope)?)))
            .transpose()
    }

    fn store_envelope(
        &self,
        username: &str,
        user_id: Option<Uuid>,
        envelope: &PasswordEnvelope,
    ) -> Result<(), AppError> {
        let mut credentials = self.credentials.lock().map_err(|_| AppError::Internal)?;
        credentials.insert(
            username.to_string(),
            StoredCredentials {
                user_id,
                envelope: encode_password_envelope(envelope),
            },
        );
        Ok(())
    }

    async fn unlock(
        &self,
        user_id: Option<Uuid>,
        envelope: &PasswordEnvelope,
        password: &SecretString,
    ) -> Result<Option<SecretBox<Vec<u8>>>, AppError> {
        match (envelope, user_id) {
            (PasswordEnvelope::Legacy { salt, master_key }, _) => {
                unlock_legacy(&self.crypto_service, salt, master_key, password).await
            }
            (_, Some(user_id)) => {
                unlock_password_envelope(&self.crypto_service, user_id, envelope, password).await
            }
            // Account-key credentials are only ever loaded with their user id.
            (_, None) => Err(AppError::Internal),
        }
    }
}

impl<TCrypto> AuthService for AuthServiceImpl<TCrypto>
where
    TCrypto: CryptoService + Send + Sync,
{
    /// New accounts use the legacy envelope so multi-account vaults can still share vaults;
    /// single-account vaults move to an account key at bootstrap or at their next login.
    async fn create_user(
        &self,
        username: &str,
        password: SecretBox<Vec<u8>>,
    ) -> Result<(), AppError> {
        self.ensure_not_shutting_down()?;

        if username.trim().is_empty() {
            return Err(AppError::Validation(
                "username must not be empty".to_string(),
            ));
        }

        {
            let credentials = self.credentials.lock().map_err(|_| AppError::Internal)?;
            if credentials.contains_key(username) {
                return Err(AppError::Conflict("username already exists".to_string()));
            }
            // Nobody could share a vault with the existing account-key account.
            if credentials.values().any(|stored| {
                matches!(
                    stored.envelope.expose_secret().first(),
                    Some(&(UNBOUND_ACCOUNT_KEY_ENVELOPE_VERSION | ACCOUNT_KEY_ENVELOPE_VERSION))
                )
            }) {
                return Err(AppError::SingleAccountVault);
            }
        }

        let secret_password = Self::password_to_secret_string(&password)?;
        let salt = self.crypto_service.generate_kdf_salt().await?;
        let master_key = self
            .crypto_service
            .derive_key(&secret_password, &salt)
            .await?;

        self.store_envelope(
            username,
            None,
            &PasswordEnvelope::Legacy { salt, master_key },
        )
    }

    async fn verify_password(
        &self,
        username: &str,
        password: SecretBox<Vec<u8>>,
    ) -> Result<bool, AppError> {
        self.ensure_not_shutting_down()?;

        let (user_id, envelope) =
            self.stored_credentials(username)?
                .ok_or(AppError::Authorization(
                    AccessDeniedReason::InvalidCredentials,
                ))?;
        let password = Self::password_to_secret_string(&password)?;
        Ok(self.unlock(user_id, &envelope, &password).await?.is_some())
    }

    async fn change_password(
        &self,
        username: &str,
        current_password: SecretBox<Vec<u8>>,
        new_password: SecretBox<Vec<u8>>,
    ) -> Result<(), AppError> {
        self.ensure_not_shutting_down()?;

        if bool::from(
            current_password
                .expose_secret()
                .as_slice()
                .ct_eq(new_password.expose_secret().as_slice()),
        ) {
            return Err(AppError::Validation(
                "new password must be different from current password".to_string(),
            ));
        }

        let current_secret = Self::password_to_secret_string(&current_password)?;
        let new_secret = Self::password_to_secret_string(&new_password)?;

        let (user_id, envelope) =
            self.stored_credentials(username)?
                .ok_or(AppError::Authorization(
                    AccessDeniedReason::InvalidCredentials,
                ))?;
        let key = self
            .unlock(user_id, &envelope, &current_secret)
            .await?
            .ok_or(AppError::Authorization(
                AccessDeniedReason::InvalidCredentials,
            ))?;

        let replacement = match envelope {
            PasswordEnvelope::AccountKey { .. } => {
                let user_id = user_id.ok_or(AppError::Internal)?;
                wrap_account_key(&self.crypto_service, user_id, &new_secret, &key).await?
            }
            // A bound envelope would claim that every record is bound, which this service
            // cannot check: `UserService::change_master_password` binds them first.
            PasswordEnvelope::UnboundAccountKey { .. } => {
                return Err(AppError::Validation(
                    "credentials must be upgraded before the password changes".to_string(),
                ));
            }
            PasswordEnvelope::Legacy { .. } => {
                let salt = self.crypto_service.generate_kdf_salt().await?;
                let master_key = self.crypto_service.derive_key(&new_secret, &salt).await?;
                PasswordEnvelope::Legacy { salt, master_key }
            }
        };
        self.store_envelope(username, user_id, &replacement)
    }

    async fn derive_key_if_valid(
        &self,
        username: &str,
        password: SecretBox<Vec<u8>>,
    ) -> Result<Option<SecretBox<Vec<u8>>>, AppError> {
        self.ensure_not_shutting_down()?;

        let Some((user_id, envelope)) = self.stored_credentials(username)? else {
            return Ok(None);
        };
        let password = Self::password_to_secret_string(&password)?;
        self.unlock(user_id, &envelope, &password).await
    }

    async fn upsert_password_envelope(
        &self,
        username: &str,
        user_id: Uuid,
        password_envelope: SecretBox<Vec<u8>>,
    ) -> Result<(), AppError> {
        self.ensure_not_shutting_down()?;

        if username.trim().is_empty() {
            return Err(AppError::Validation(
                "username must not be empty".to_string(),
            ));
        }

        decode_password_envelope(&password_envelope)?;

        let mut credentials = self.credentials.lock().map_err(|_| AppError::Internal)?;
        credentials.insert(
            username.to_string(),
            StoredCredentials {
                user_id: Some(user_id),
                envelope: password_envelope,
            },
        );
        Ok(())
    }

    async fn get_password_envelope(&self, username: &str) -> Result<SecretBox<Vec<u8>>, AppError> {
        self.ensure_not_shutting_down()?;

        let credentials = self.credentials.lock().map_err(|_| AppError::Internal)?;
        let stored = credentials.get(username).ok_or(AppError::Authorization(
            AccessDeniedReason::InvalidCredentials,
        ))?;
        Ok(SecretBox::new(Box::new(
            stored.envelope.expose_secret().clone(),
        )))
    }

    fn signal_shutdown(&self) {
        self.shutdown_in_progress.store(true, Ordering::SeqCst);
    }
}

#[cfg(test)]
mod tests {
    // `#[tokio::test]` expands to `Runtime::build().expect(..)`, which `disallowed_methods`
    // reports here. Test code stays covered by `clippy::unwrap_used` / `clippy::expect_used`,
    // enforced by `cargo clippy-secure` in CI.
    #![allow(clippy::disallowed_methods)]
    use super::{
        AuthService, AuthServiceImpl, PasswordEnvelope, decode_password_envelope,
        encode_password_envelope, wrap_account_key,
    };
    use crate::errors::AppError;
    use crate::services::account_key::generate_account_key;
    use crate::services::crypto_service::{CryptoServiceImpl, KdfConfig};
    use anyhow::Context as _;
    use secrecy::{ExposeSecret, SecretBox, SecretString};
    use uuid::Uuid;

    const USER: Uuid = Uuid::from_u128(7);

    fn fast_crypto() -> CryptoServiceImpl {
        CryptoServiceImpl::new(KdfConfig {
            memory_cost_kib: 1024,
            time_cost: 1,
            parallelism: 1,
            output_len: 32,
        })
    }

    fn secret(value: &str) -> SecretBox<Vec<u8>> {
        SecretBox::new(Box::new(value.as_bytes().to_vec()))
    }

    /// Credentials loaded the way startup loads them, for an account-key account.
    async fn account_key_service(
        password: &str,
    ) -> anyhow::Result<(AuthServiceImpl<CryptoServiceImpl>, Vec<u8>)> {
        let account_key = generate_account_key().context("account key")?;
        let envelope = wrap_account_key(
            &fast_crypto(),
            USER,
            &SecretString::new(password.into()),
            &account_key,
        )
        .await
        .context("wrap account key")?;
        let service = AuthServiceImpl::new(fast_crypto());
        service
            .upsert_password_envelope("alice", USER, encode_password_envelope(&envelope))
            .await
            .context("load credentials")?;
        Ok((service, account_key.expose_secret().clone()))
    }

    #[tokio::test]
    async fn password_envelope_roundtrip_keeps_credentials_valid() {
        let source = AuthServiceImpl::new(CryptoServiceImpl::with_defaults());
        let create_result = source
            .create_user("alice", SecretBox::new(Box::new(b"ChangeMe#2026".to_vec())))
            .await;
        assert!(create_result.is_ok(), "source create_user should succeed");
        if create_result.is_err() {
            return;
        }

        let envelope_result = source.get_password_envelope("alice").await;
        assert!(
            envelope_result.is_ok(),
            "export password envelope should succeed"
        );
        let envelope = match envelope_result {
            Ok(value) => value,
            Err(_) => return,
        };

        let restored = AuthServiceImpl::new(CryptoServiceImpl::with_defaults());
        let import_result = restored
            .upsert_password_envelope("alice", USER, envelope)
            .await;
        assert!(
            import_result.is_ok(),
            "import password envelope should succeed"
        );
        if import_result.is_err() {
            return;
        }

        let verify_ok = restored
            .verify_password("alice", SecretBox::new(Box::new(b"ChangeMe#2026".to_vec())))
            .await;
        assert!(
            matches!(verify_ok, Ok(true)),
            "restored credentials should validate"
        );
    }

    #[tokio::test]
    async fn change_password_persisted_envelope_works_after_reload() {
        let source = AuthServiceImpl::new(CryptoServiceImpl::with_defaults());
        let create_result = source
            .create_user(
                "bob",
                SecretBox::new(Box::new(b"OldPassword#2026".to_vec())),
            )
            .await;
        assert!(create_result.is_ok(), "create_user should succeed");
        if create_result.is_err() {
            return;
        }

        let change_result = source
            .change_password(
                "bob",
                SecretBox::new(Box::new(b"OldPassword#2026".to_vec())),
                SecretBox::new(Box::new(b"NewPassword#2026".to_vec())),
            )
            .await;
        assert!(change_result.is_ok(), "change_password should succeed");
        if change_result.is_err() {
            return;
        }

        let envelope_result = source.get_password_envelope("bob").await;
        assert!(
            envelope_result.is_ok(),
            "export password envelope should succeed"
        );
        let envelope = match envelope_result {
            Ok(value) => value,
            Err(_) => return,
        };

        let restored = AuthServiceImpl::new(CryptoServiceImpl::with_defaults());
        let import_result = restored
            .upsert_password_envelope("bob", USER, envelope)
            .await;
        assert!(
            import_result.is_ok(),
            "import password envelope should succeed"
        );
        if import_result.is_err() {
            return;
        }

        let old_password_check = restored
            .verify_password(
                "bob",
                SecretBox::new(Box::new(b"OldPassword#2026".to_vec())),
            )
            .await;
        assert!(
            matches!(old_password_check, Ok(false)),
            "old password should be rejected"
        );

        let new_password_check = restored
            .verify_password(
                "bob",
                SecretBox::new(Box::new(b"NewPassword#2026".to_vec())),
            )
            .await;
        assert!(
            matches!(new_password_check, Ok(true)),
            "new password should be accepted"
        );
    }

    #[tokio::test]
    async fn change_password_rejects_identical_value() {
        let service = AuthServiceImpl::new(CryptoServiceImpl::with_defaults());
        let create_result = service
            .create_user(
                "eve",
                SecretBox::new(Box::new(b"SamePassword#2026".to_vec())),
            )
            .await;
        assert!(create_result.is_ok(), "create_user should succeed");
        if create_result.is_err() {
            return;
        }

        let result = service
            .change_password(
                "eve",
                SecretBox::new(Box::new(b"SamePassword#2026".to_vec())),
                SecretBox::new(Box::new(b"SamePassword#2026".to_vec())),
            )
            .await;

        assert!(
            matches!(result, Err(AppError::Validation(_))),
            "identical password replacement must be rejected"
        );
    }

    #[tokio::test]
    async fn account_key_opens_only_with_its_password() -> anyhow::Result<()> {
        let (service, account_key) = account_key_service("correct horse battery").await?;

        let opened = service
            .derive_key_if_valid("alice", secret("correct horse battery"))
            .await
            .context("derive")?
            .context("the password opens the account key")?;
        assert_eq!(opened.expose_secret(), &account_key);

        assert!(
            service
                .derive_key_if_valid("alice", secret("wrong horse battery"))
                .await
                .context("derive")?
                .is_none()
        );
        assert!(
            !service
                .verify_password("alice", secret("wrong horse battery"))
                .await
                .context("verify")?
        );
        Ok(())
    }

    #[tokio::test]
    async fn changing_the_password_keeps_the_account_key() -> anyhow::Result<()> {
        let (service, account_key) = account_key_service("first password here").await?;

        service
            .change_password(
                "alice",
                secret("first password here"),
                secret("second password here"),
            )
            .await
            .context("change password")?;

        let opened = service
            .derive_key_if_valid("alice", secret("second password here"))
            .await
            .context("derive")?
            .context("new password opens the account key")?;
        assert_eq!(opened.expose_secret(), &account_key);
        assert!(
            service
                .derive_key_if_valid("alice", secret("first password here"))
                .await
                .context("derive")?
                .is_none()
        );
        Ok(())
    }

    #[tokio::test]
    async fn account_key_envelope_survives_encoding() -> anyhow::Result<()> {
        let (service, _) = account_key_service("some password value").await?;
        let encoded = service
            .get_password_envelope("alice")
            .await
            .context("envelope")?;
        let decoded = decode_password_envelope(&encoded).context("decode")?;
        assert!(decoded.is_account_key());
        assert_eq!(
            encode_password_envelope(&decoded).expose_secret(),
            encoded.expose_secret()
        );
        assert!(matches!(decoded, PasswordEnvelope::AccountKey { .. }));
        Ok(())
    }

    #[tokio::test]
    async fn no_second_account_next_to_an_account_key_account() -> anyhow::Result<()> {
        let (service, _) = account_key_service("some password value").await?;

        let result = service
            .create_user("bob", secret("another password value"))
            .await;

        assert!(matches!(result, Err(AppError::SingleAccountVault)));
        Ok(())
    }
}
