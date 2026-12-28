//! Text values sealed under a vault key for storage in the plaintext `metadata_json` column.
//!
//! Layout: base64 of a value bound to its secret, vault and JSON key (see [`crate::services::aad`]).
//! Shared by [`crate::services::ssh_passphrase`] and [`crate::services::totp_entry`].

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use secrecy::{ExposeSecret, SecretBox};
use serde_json::{Map, Value};
use zeroize::{Zeroize, Zeroizing};

use crate::errors::AppError;
use crate::services::aad::{
    AadContext, SealedField, SecretRef, UnboundLayout, is_unbound_versioned, open_blob,
    open_unbound_blob, seal_blob,
};
use crate::services::crypto_service::CryptoService;

/// Seals `plaintext` under `vault_key`, returning the base64 value to store.
pub(crate) async fn seal<C>(
    crypto: &C,
    vault_key: &SecretBox<Vec<u8>>,
    secret: SecretRef,
    field: SealedField,
    plaintext: &str,
) -> Result<String, AppError>
where
    C: CryptoService + Sync,
{
    let plaintext = SecretBox::new(Box::new(plaintext.as_bytes().to_vec()));
    let aad = AadContext::metadata_field(secret, field);
    let blob = seal_blob(crypto, vault_key, &plaintext, &aad).await?;
    Ok(STANDARD.encode(blob.expose_secret()))
}

/// Opens a value produced by [`seal`]. The result is wiped on drop.
pub(crate) async fn open<C>(
    crypto: &C,
    vault_key: &SecretBox<Vec<u8>>,
    secret: SecretRef,
    field: SealedField,
    sealed: &str,
) -> Result<Zeroizing<String>, AppError>
where
    C: CryptoService + Sync,
{
    let blob = decode_base64(sealed)?;
    let aad = AadContext::metadata_field(secret, field);
    let plaintext = open_blob(crypto, vault_key, &blob, &aad).await?;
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

fn decode_base64(sealed: &str) -> Result<Zeroizing<Vec<u8>>, AppError> {
    STANDARD
        .decode(sealed)
        .map(Zeroizing::new)
        .map_err(|_| AppError::Crypto("sealed value is not valid base64".to_string()))
}

/// Binds the sealed fields of `metadata_json` written before the binding to `secret`.
///
/// Returns the new metadata, `None` when there is nothing to bind, and the number of older
/// fields that do not open: those are kept as they are.
pub(crate) async fn bind_metadata<C>(
    crypto: &C,
    vault_key: &SecretBox<Vec<u8>>,
    secret: SecretRef,
    metadata_json: &str,
) -> Result<(Option<String>, usize), AppError>
where
    C: CryptoService + Sync,
{
    // Metadata that is not a JSON object holds no sealed field.
    let Some(mut object) = parse_object(Some(metadata_json)).ok().flatten() else {
        return Ok((None, 0));
    };
    let mut bound = false;
    let mut unreadable = 0_usize;
    for field in SealedField::ALL {
        let Some(blob) = object
            .get(field.json_key())
            .and_then(Value::as_str)
            .and_then(|sealed| decode_base64(sealed).ok())
            .filter(|blob| is_unbound_versioned(blob))
        else {
            continue;
        };
        match open_unbound_blob(crypto, vault_key, &blob, UnboundLayout::Versioned).await {
            Ok(plaintext) => {
                let aad = AadContext::metadata_field(secret, field);
                let blob = seal_blob(crypto, vault_key, &plaintext, &aad).await?;
                object.insert(
                    field.json_key().to_string(),
                    Value::String(STANDARD.encode(blob.expose_secret())),
                );
                bound = true;
            }
            Err(_) => unreadable = unreadable.saturating_add(1),
        }
    }
    Ok((bound.then(|| Value::Object(object).to_string()), unreadable))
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
