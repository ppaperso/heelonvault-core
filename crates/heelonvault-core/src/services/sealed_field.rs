//! Text values sealed under a vault key for storage in the plaintext `metadata_json` column.
//!
//! Layout: base64 of the versioned [`encode_envelope`] (AES-256-GCM under the vault key).
//! Shared by [`crate::services::ssh_passphrase`] and [`crate::services::totp_entry`].

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use secrecy::{ExposeSecret, SecretBox};
use serde_json::{Map, Value};
use zeroize::{Zeroize, Zeroizing};

use crate::errors::AppError;
use crate::services::crypto_service::{CryptoService, decode_envelope, encode_envelope};

/// Seals `plaintext` under `vault_key`, returning the base64 value to store.
pub(crate) async fn seal<C>(
    crypto: &C,
    vault_key: &SecretBox<Vec<u8>>,
    plaintext: &str,
) -> Result<String, AppError>
where
    C: CryptoService + Sync,
{
    let plaintext = SecretBox::new(Box::new(plaintext.as_bytes().to_vec()));
    let payload = crypto.encrypt(&plaintext, vault_key).await?;
    Ok(STANDARD.encode(encode_envelope(&payload).expose_secret()))
}

/// Opens a value produced by [`seal`]. The result is wiped on drop.
pub(crate) async fn open<C>(
    crypto: &C,
    vault_key: &SecretBox<Vec<u8>>,
    sealed: &str,
) -> Result<Zeroizing<String>, AppError>
where
    C: CryptoService + Sync,
{
    let envelope = Zeroizing::new(
        STANDARD
            .decode(sealed)
            .map_err(|_| AppError::Crypto("sealed value is not valid base64".to_string()))?,
    );
    let payload = decode_envelope(&envelope)?;
    let plaintext = crypto.decrypt(&payload, vault_key).await?;
    match String::from_utf8(plaintext.expose_secret().clone()) {
        Ok(text) => Ok(Zeroizing::new(text)),
        Err(error) => {
            error.into_bytes().zeroize();
            Err(AppError::Crypto(
                "sealed value is not valid UTF-8".to_string(),
            ))
        }
    }
}

/// Parses `metadata_json` as a JSON object; `Ok(None)` when it is absent or blank.
pub(crate) fn parse_object(
    metadata_json: Option<&str>,
) -> Result<Option<Map<String, Value>>, AppError> {
    let Some(raw) = metadata_json.filter(|raw| !raw.trim().is_empty()) else {
        return Ok(None);
    };
    match serde_json::from_str::<Value>(raw) {
        Ok(Value::Object(object)) => Ok(Some(object)),
        Ok(_) => Err(AppError::Validation(
            "secret metadata is not a JSON object".to_string(),
        )),
        Err(_) => Err(AppError::Validation(
            "secret metadata is not valid JSON".to_string(),
        )),
    }
}
