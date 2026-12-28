//! The account key: a random key that wraps every vault key of an account. It is stored only
//! encrypted, under the password (see `auth_service`) and under the recovery phrase (here).

use secrecy::{ExposeSecret, SecretBox, SecretString};
use subtle::ConstantTimeEq;
use uuid::Uuid;
use zeroize::Zeroizing;

use crate::errors::AppError;
use crate::repositories::user_repository::UserKeyMaterialRepository;
use crate::services::aad::{AadContext, UnboundLayout, open_blob, open_unbound_blob, seal_blob};
use crate::services::crypto_service::{CryptoService, KDF_SALT_LEN};

pub const ACCOUNT_KEY_LEN: usize = 32;
/// `1 || salt || nonce || ciphertext`, not bound to its account. Only the phrase can replace
/// it, so it stays readable until the phrase is typed again.
const UNBOUND_ENVELOPE_VERSION: u8 = 1;
/// `2 || salt || value bound to the account` (see `services::aad`).
const RECOVERY_KEY_ENVELOPE_VERSION: u8 = 2;
/// Keeps this derivation distinct from the `.hvb` key and the phrase verifier.
const RECOVERY_KEK_DOMAIN: &str = "heelonvault/recovery-key/v1\n";

pub fn generate_account_key() -> Result<SecretBox<Vec<u8>>, AppError> {
    let mut key = Zeroizing::new(vec![0_u8; ACCOUNT_KEY_LEN]);
    getrandom::fill(key.as_mut_slice())
        .map_err(|err| AppError::Crypto(format!("account key generation failed: {err}")))?;
    Ok(SecretBox::new(Box::new(key.to_vec())))
}

async fn derive_recovery_kek<C>(
    crypto: &C,
    phrase: &SecretString,
    salt: &SecretBox<Vec<u8>>,
) -> Result<SecretBox<Vec<u8>>, AppError>
where
    C: CryptoService + Send + Sync,
{
    // Lower case and single spaces: the phrase must open whatever way it is retyped.
    let words = phrase
        .expose_secret()
        .split_whitespace()
        .map(str::to_lowercase)
        .collect::<Vec<_>>()
        .join(" ");
    let mut input = Zeroizing::new(String::with_capacity(
        RECOVERY_KEK_DOMAIN.len() + words.len(),
    ));
    input.push_str(RECOVERY_KEK_DOMAIN);
    input.push_str(words.as_str());
    drop(Zeroizing::new(words));
    crypto
        .derive_key(&SecretString::new(input.as_str().into()), salt)
        .await
}

/// Seals the account key of `user_id`; the result opens with the recovery phrase alone.
pub async fn seal_with_recovery_phrase<C>(
    crypto: &C,
    user_id: Uuid,
    phrase: &SecretString,
    account_key: &SecretBox<Vec<u8>>,
) -> Result<SecretBox<Vec<u8>>, AppError>
where
    C: CryptoService + Send + Sync,
{
    let salt = crypto.generate_kdf_salt().await?;
    if salt.expose_secret().len() != KDF_SALT_LEN {
        return Err(AppError::Crypto(
            "unexpected salt length for the recovery key".to_string(),
        ));
    }
    let kek = derive_recovery_kek(crypto, phrase, &salt).await?;
    let sealed = seal_blob(
        crypto,
        &kek,
        account_key,
        &AadContext::recovery_key_envelope(user_id),
    )
    .await?;

    let sealed = sealed.expose_secret();
    let mut envelope = Vec::with_capacity(1 + KDF_SALT_LEN + sealed.len());
    envelope.push(RECOVERY_KEY_ENVELOPE_VERSION);
    envelope.extend_from_slice(salt.expose_secret());
    envelope.extend_from_slice(sealed);
    Ok(SecretBox::new(Box::new(envelope)))
}

/// Whether a stored recovery envelope is bound to its account.
fn is_bound_envelope(envelope: &SecretBox<Vec<u8>>) -> bool {
    envelope.expose_secret().first() == Some(&RECOVERY_KEY_ENVELOPE_VERSION)
}

/// Fails when `phrase` is not the one the envelope was sealed with, or when a bound envelope
/// belongs to another account. The version byte alone decides how the envelope is read.
pub async fn open_with_recovery_phrase<C>(
    crypto: &C,
    user_id: Uuid,
    phrase: &SecretString,
    envelope: &SecretBox<Vec<u8>>,
) -> Result<SecretBox<Vec<u8>>, AppError>
where
    C: CryptoService + Send + Sync,
{
    let malformed = || AppError::Validation("recovery key envelope is malformed".to_string());
    let (version, rest) = envelope
        .expose_secret()
        .split_first()
        .ok_or_else(malformed)?;
    let (salt, sealed) = rest
        .split_first_chunk::<KDF_SALT_LEN>()
        .filter(|(_, sealed)| !sealed.is_empty())
        .ok_or_else(malformed)?;
    if !matches!(
        *version,
        UNBOUND_ENVELOPE_VERSION | RECOVERY_KEY_ENVELOPE_VERSION
    ) {
        return Err(malformed());
    }

    let salt = SecretBox::new(Box::new(salt.to_vec()));
    let kek = derive_recovery_kek(crypto, phrase, &salt).await?;
    if *version == RECOVERY_KEY_ENVELOPE_VERSION {
        let aad = AadContext::recovery_key_envelope(user_id);
        open_blob(crypto, &kek, sealed, &aad).await
    } else {
        open_unbound_blob(crypto, &kek, sealed, UnboundLayout::NonceCiphertext).await
    }
}

/// Reseals the account key with `phrase` unless the stored envelope is bound to the account and
/// already opens to it.
/// Returns whether a new envelope was written.
pub async fn ensure_recovery_key<U, C>(
    users: &U,
    crypto: &C,
    user_id: Uuid,
    account_key: &SecretBox<Vec<u8>>,
    phrase: &SecretString,
) -> Result<bool, AppError>
where
    U: UserKeyMaterialRepository + Send + Sync,
    C: CryptoService + Send + Sync,
{
    if let Some(existing) = users.get_recovery_key_envelope(user_id).await?
        && is_bound_envelope(&existing)
        && let Ok(opened) = open_with_recovery_phrase(crypto, user_id, phrase, &existing).await
        && bool::from(
            opened
                .expose_secret()
                .as_slice()
                .ct_eq(account_key.expose_secret().as_slice()),
        )
    {
        return Ok(false);
    }

    let envelope = seal_with_recovery_phrase(crypto, user_id, phrase, account_key).await?;
    users.set_recovery_key_envelope(user_id, envelope).await?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    // `#[tokio::test]` expands to `Runtime::build().expect(..)`, which `disallowed_methods`
    // reports here. Test code stays covered by `clippy::unwrap_used` / `clippy::expect_used`,
    // enforced by `cargo clippy-secure` in CI.
    #![allow(clippy::disallowed_methods)]
    // `#[tokio::test]` expands to a runtime builder that calls `expect`.
    use secrecy::{ExposeSecret, SecretString};
    use uuid::Uuid;

    use crate::errors::AppError;
    use crate::services::crypto_service::{CryptoServiceImpl, KdfConfig};

    use super::{generate_account_key, open_with_recovery_phrase, seal_with_recovery_phrase};

    const USER: Uuid = Uuid::from_u128(7);
    const PHRASE: &str =
        "abandon ability able about above absent absorb abstract absurd abuse access accident";

    fn fast_crypto() -> CryptoServiceImpl {
        CryptoServiceImpl::new(KdfConfig {
            memory_cost_kib: 1024,
            time_cost: 1,
            parallelism: 1,
            output_len: 32,
        })
    }

    #[tokio::test]
    async fn sealed_key_opens_with_the_phrase_however_it_is_retyped() -> Result<(), AppError> {
        let crypto = fast_crypto();
        let account_key = generate_account_key()?;
        let sealed = seal_with_recovery_phrase(
            &crypto,
            USER,
            &SecretString::new(PHRASE.into()),
            &account_key,
        )
        .await?;

        let retyped = format!("  {}  ", PHRASE.to_uppercase().replace(' ', "   "));
        let opened =
            open_with_recovery_phrase(&crypto, USER, &SecretString::new(retyped.into()), &sealed)
                .await?;

        assert_eq!(opened.expose_secret(), account_key.expose_secret());
        Ok(())
    }

    #[tokio::test]
    async fn sealed_key_does_not_open_with_another_phrase() -> Result<(), AppError> {
        let crypto = fast_crypto();
        let account_key = generate_account_key()?;
        let sealed = seal_with_recovery_phrase(
            &crypto,
            USER,
            &SecretString::new(PHRASE.into()),
            &account_key,
        )
        .await?;

        let other = SecretString::new("zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo wrong".into());
        assert!(
            open_with_recovery_phrase(&crypto, USER, &other, &sealed)
                .await
                .is_err()
        );
        Ok(())
    }

    #[tokio::test]
    async fn sealed_key_is_bound_to_its_account_and_version() -> Result<(), AppError> {
        let crypto = fast_crypto();
        let account_key = generate_account_key()?;
        let phrase = SecretString::new(PHRASE.into());
        let sealed = seal_with_recovery_phrase(&crypto, USER, &phrase, &account_key).await?;

        let other_user = Uuid::from_u128(8);
        assert!(
            open_with_recovery_phrase(&crypto, other_user, &phrase, &sealed)
                .await
                .is_err()
        );
        // Relabelled as the older version, it must not be read without its context.
        let mut relabelled = sealed.expose_secret().clone();
        relabelled[0] = super::UNBOUND_ENVELOPE_VERSION;
        assert!(
            open_with_recovery_phrase(
                &crypto,
                USER,
                &phrase,
                &secrecy::SecretBox::new(Box::new(relabelled))
            )
            .await
            .is_err()
        );
        Ok(())
    }
}
