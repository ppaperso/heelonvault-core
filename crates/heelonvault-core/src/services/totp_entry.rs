//! Site TOTP (RFC 6238) codes stored with password entries.
//!
//! The user pastes the `otpauth://totp/…` URI or the base32 key a site shows when it enables
//! two-factor authentication. The parsed configuration is normalized to an `otpauth://` URI
//! and sealed under the vault key in `metadata_json` under [`SEALED_METADATA_KEY`], like an
//! SSH key passphrase: the TOTP key never reaches the plaintext column, display models,
//! logs or errors. Codes are computed on demand from the opened configuration.
//!
//! This is not HeelonVault's own login second factor ([`crate::services::totp_service`]).

use std::fmt::Write as _;
use std::time::{SystemTime, UNIX_EPOCH};

use secrecy::SecretBox;
use serde_json::Value;
use totp_rs::{Algorithm, Builder, Secret, Totp, TotpError};
use zeroize::Zeroizing;

use crate::errors::AppError;
use crate::services::aad::{SealedField, SecretRef};
use crate::services::crypto_service::CryptoService;
use crate::services::sealed_field::{self, parse_object};

/// Metadata key holding the sealed TOTP configuration of a password entry.
pub const SEALED_METADATA_KEY: &str = SealedField::Totp.json_key();
/// Metadata key holding the code period in seconds, in clear: not secret, it lets the list
/// draw the countdown without opening the key.
pub const PERIOD_METADATA_KEY: &str = "totp_period";
/// Metadata key holding the number of digits of a code, in clear (not secret).
pub const DIGITS_METADATA_KEY: &str = "totp_digits";
/// Shortest accepted key: 80 bits. RFC 4226 asks for 128, but many sites still issue
/// 80-bit keys, which authenticator apps accept.
pub const MIN_SECRET_BYTES: usize = 10;
/// Longest accepted period, in seconds.
pub const MAX_PERIOD_SECONDS: u64 = 600;
const DEFAULT_DIGITS: u8 = 6;
const DEFAULT_PERIOD_SECONDS: u64 = 30;

/// Why a pasted TOTP key or URI was refused. Never carries the input.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum TotpInputError {
    /// Nothing was entered.
    #[error("no TOTP key was entered")]
    Empty,
    /// Neither a base32 key nor a readable `otpauth://totp/` URI.
    #[error("the TOTP key or otpauth URI is not valid")]
    Invalid,
    /// The key is shorter than [`MIN_SECRET_BYTES`].
    #[error("the TOTP key is too short")]
    SecretTooShort,
    /// A counter-based (HOTP) URI, or an algorithm, digit count or period not supported.
    #[error("the TOTP parameters are not supported")]
    Unsupported,
}

/// A parsed site TOTP configuration. `Debug` never prints the key.
pub struct TotpConfig {
    totp: Totp,
}

impl std::fmt::Debug for TotpConfig {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("TotpConfig(<redacted>)")
    }
}

/// One TOTP code and the whole seconds it stays valid. `Debug` never prints the code.
pub struct TotpCode {
    code: Zeroizing<String>,
    seconds_left: u64,
    period: u64,
    step: u64,
}

impl TotpCode {
    /// The code digits.
    pub fn code(&self) -> &str {
        &self.code
    }

    /// Whole seconds before the next code, at least 1.
    pub fn seconds_left(&self) -> u64 {
        self.seconds_left
    }

    /// Seconds a code stays valid.
    pub fn period(&self) -> u64 {
        self.period
    }

    /// Time step of this code (Unix time divided by the period): it changes with the code.
    pub fn step(&self) -> u64 {
        self.step
    }
}

impl std::fmt::Debug for TotpCode {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("TotpCode")
            .field("code", &"<redacted>")
            .field("seconds_left", &self.seconds_left)
            .finish()
    }
}

impl TotpConfig {
    /// Parses an `otpauth://totp/…` URI or a base32 key. Spaces, hyphens, padding and lower
    /// case in a base32 key are accepted, as sites often display it in groups.
    pub fn parse(input: &str) -> Result<Self, TotpInputError> {
        let input = input.trim();
        if input.is_empty() {
            return Err(TotpInputError::Empty);
        }
        let totp = if input
            .get(..10)
            .is_some_and(|scheme| scheme.eq_ignore_ascii_case("otpauth://"))
        {
            Totp::from_url_unchecked(normalize_uri(input).as_str()).map_err(
                |error| match error {
                    TotpError::InvalidHost { .. } | TotpError::InvalidAlgorithm { .. } => {
                        TotpInputError::Unsupported
                    }
                    _ => TotpInputError::Invalid,
                },
            )?
        } else {
            let normalized = normalize_key(input);
            let secret = Secret::try_from_base32(normalized.as_str())
                .map_err(|_| TotpInputError::Invalid)?;
            Builder::new()
                .with_algorithm(Algorithm::SHA1)
                .with_digits(DEFAULT_DIGITS)
                .with_step_duration(DEFAULT_PERIOD_SECONDS)
                .with_secret(secret)
                .build_noncompliant()
        };
        Self::validate(totp)
    }

    fn validate(totp: Totp) -> Result<Self, TotpInputError> {
        if !matches!(
            totp.algorithm(),
            Algorithm::SHA1 | Algorithm::SHA256 | Algorithm::SHA512
        ) || !(6..=8).contains(&totp.digits())
            || !(1..=MAX_PERIOD_SECONDS).contains(&totp.step())
        {
            return Err(TotpInputError::Unsupported);
        }
        if totp.secret().as_bytes().len() < MIN_SECRET_BYTES {
            return Err(TotpInputError::SecretTooShort);
        }
        Ok(Self { totp })
    }

    /// Issuer named by the URI, if any (e.g. the site name). Not secret.
    pub fn issuer(&self) -> Option<&str> {
        self.totp.issuer().filter(|issuer| !issuer.is_empty())
    }

    /// Number of digits of a code.
    pub fn digits(&self) -> u8 {
        self.totp.digits()
    }

    /// Seconds a code stays valid.
    pub fn period(&self) -> u64 {
        self.totp.step()
    }

    /// The code valid at `unix_seconds`.
    pub fn code_at(&self, unix_seconds: u64) -> TotpCode {
        let token = self.totp.generate(unix_seconds);
        let mut code = Zeroizing::new(String::with_capacity(8));
        // Writing into a String cannot fail.
        let _ = write!(code, "{token}");
        let period = self.totp.step();
        TotpCode {
            code,
            seconds_left: period - unix_seconds % period,
            period,
            step: unix_seconds / period,
        }
    }

    /// The code valid now, by the system clock.
    pub fn current_code(&self) -> Result<TotpCode, AppError> {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| AppError::Internal)?;
        Ok(self.code_at(now.as_secs()))
    }

    /// The text shown in the editor: the bare key when every parameter is the default and
    /// there is no label, the `otpauth://` URI otherwise. Wiped on drop.
    pub fn to_input(&self) -> Zeroizing<String> {
        let plain = matches!(self.totp.algorithm(), Algorithm::SHA1)
            && self.totp.digits() == DEFAULT_DIGITS
            && self.totp.step() == DEFAULT_PERIOD_SECONDS
            && self.issuer().is_none()
            && self.totp.account_name().is_empty();
        if plain {
            Zeroizing::new(self.totp.secret().to_base32())
        } else {
            self.to_uri()
        }
    }

    /// Normalized `otpauth://totp/` URI, the stored form. Wiped on drop.
    fn to_uri(&self) -> Zeroizing<String> {
        let key = Zeroizing::new(self.totp.secret().to_base32());
        let issuer = self.issuer();
        let account = self.totp.account_name();
        let mut uri = Zeroizing::new(String::with_capacity(128));
        uri.push_str("otpauth://totp/");
        if let Some(issuer) = issuer {
            uri.push_str(&percent_encode(issuer));
            uri.push(':');
        }
        uri.push_str(&percent_encode(account));
        uri.push_str("?secret=");
        uri.push_str(&key);
        // Writing into a String cannot fail.
        let _ = write!(
            uri,
            "&algorithm={}&digits={}&period={}",
            self.totp.algorithm().as_str(),
            self.totp.digits(),
            self.totp.step()
        );
        if let Some(issuer) = issuer {
            uri.push_str("&issuer=");
            uri.push_str(&percent_encode(issuer));
        }
        uri
    }
}

/// Base32 key as typed or displayed by a site: drops spaces, hyphens, `+`, padding and
/// percent-encoded `=`/space, and upper-cases the rest. Wiped on drop.
fn normalize_key(key: &str) -> Zeroizing<String> {
    let bytes = key.as_bytes();
    let mut normalized = Zeroizing::new(String::with_capacity(key.len()));
    let mut index = 0;
    while index < bytes.len() {
        let byte = bytes[index];
        if byte == b'%'
            && bytes
                .get(index + 1..index + 3)
                .is_some_and(|hex| hex.eq_ignore_ascii_case(b"3D") || hex == b"20")
        {
            index += 3;
            continue;
        }
        if !(byte.is_ascii_whitespace() || matches!(byte, b'-' | b'+' | b'=')) {
            normalized.push(char::from(byte.to_ascii_uppercase()));
        }
        index += 1;
    }
    normalized
}

/// The URI with its `secret` parameter normalized by [`normalize_key`]. Wiped on drop.
fn normalize_uri(uri: &str) -> Zeroizing<String> {
    let mut normalized = Zeroizing::new(String::with_capacity(uri.len()));
    let Some((base, query)) = uri.split_once('?') else {
        normalized.push_str(uri);
        return normalized;
    };
    normalized.push_str(base);
    normalized.push('?');
    for (index, pair) in query.split('&').enumerate() {
        if index > 0 {
            normalized.push('&');
        }
        match pair.split_once('=') {
            Some((name, value)) if name.eq_ignore_ascii_case("secret") => {
                normalized.push_str("secret=");
                normalized.push_str(&normalize_key(value));
            }
            _ => normalized.push_str(pair),
        }
    }
    normalized
}

/// Percent-encodes everything but RFC 3986 unreserved characters.
fn percent_encode(text: &str) -> String {
    let mut encoded = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            encoded.push(char::from(byte));
        } else {
            // Writing into a String cannot fail.
            let _ = write!(encoded, "%{byte:02X}");
        }
    }
    encoded
}

/// What a save does to the TOTP of a password entry. `Debug` never prints the key.
pub enum TotpChange {
    /// Keep the configuration currently stored (none for a new entry).
    Keep,
    /// Store this configuration.
    Set(TotpConfig),
    /// Remove the stored configuration.
    Clear,
}

impl std::fmt::Debug for TotpChange {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::Keep => "Keep",
            Self::Set(_) => "Set(<redacted>)",
            Self::Clear => "Clear",
        })
    }
}

/// Non-secret display parameters of a stored TOTP: enough to draw its countdown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TotpDisplay {
    /// Seconds a code stays valid.
    pub period: u64,
    /// Number of digits of a code.
    pub digits: u8,
}

/// Display parameters of the TOTP stored in `metadata`, `None` without one. Missing or
/// out-of-range values fall back to the defaults (30 s, 6 digits). Reads no secret.
pub fn display(metadata: &Value) -> Option<TotpDisplay> {
    if !has_totp(metadata) {
        return None;
    }
    let period = metadata
        .get(PERIOD_METADATA_KEY)
        .and_then(Value::as_u64)
        .filter(|period| (1..=MAX_PERIOD_SECONDS).contains(period))
        .unwrap_or(DEFAULT_PERIOD_SECONDS);
    let digits = metadata
        .get(DIGITS_METADATA_KEY)
        .and_then(Value::as_u64)
        .and_then(|digits| u8::try_from(digits).ok())
        .filter(|digits| (6..=8).contains(digits))
        .unwrap_or(DEFAULT_DIGITS);
    Some(TotpDisplay { period, digits })
}

/// Whether `metadata` (a parsed `metadata_json`) holds a sealed TOTP. Reads no secret.
pub fn has_totp(metadata: &Value) -> bool {
    metadata
        .get(SEALED_METADATA_KEY)
        .and_then(Value::as_str)
        .is_some_and(|sealed| !sealed.is_empty())
}

/// Seals `config` under `vault_key`, returning the value stored under
/// [`SEALED_METADATA_KEY`].
pub async fn seal<C>(
    crypto: &C,
    vault_key: &SecretBox<Vec<u8>>,
    secret: SecretRef,
    config: &TotpConfig,
) -> Result<String, AppError>
where
    C: CryptoService + Sync,
{
    sealed_field::seal(
        crypto,
        vault_key,
        secret,
        SealedField::Totp,
        &config.to_uri(),
    )
    .await
}

/// Opens a value produced by [`seal`].
pub async fn open<C>(
    crypto: &C,
    vault_key: &SecretBox<Vec<u8>>,
    secret: SecretRef,
    sealed: &str,
) -> Result<TotpConfig, AppError>
where
    C: CryptoService + Sync,
{
    let uri = sealed_field::open(crypto, vault_key, secret, SealedField::Totp, sealed).await?;
    TotpConfig::parse(&uri)
        .map_err(|_| AppError::Validation("stored TOTP configuration is not valid".to_string()))
}

/// Opens the TOTP stored in `metadata_json`; `Ok(None)` when there is none.
pub async fn open_from_metadata<C>(
    crypto: &C,
    vault_key: &SecretBox<Vec<u8>>,
    secret: SecretRef,
    metadata_json: Option<&str>,
) -> Result<Option<TotpConfig>, AppError>
where
    C: CryptoService + Sync,
{
    let Some(object) = parse_object(metadata_json)? else {
        return Ok(None);
    };
    match object
        .get(SEALED_METADATA_KEY)
        .and_then(Value::as_str)
        .filter(|sealed| !sealed.is_empty())
    {
        Some(sealed) => open(crypto, vault_key, secret, sealed).await.map(Some),
        None => Ok(None),
    }
}

/// Applies `change` to the metadata about to be saved for a password entry.
///
/// `metadata_json` is the new metadata built by the caller; any TOTP key in it is dropped.
/// `secret` is the item and the vault it is saved in: the sealed value only opens there.
/// `current_metadata_json` is the entry's metadata as stored now (read after any vault
/// move, so a kept value is sealed under `vault_key`); `None` for a new entry.
pub async fn apply_change<C>(
    crypto: &C,
    vault_key: &SecretBox<Vec<u8>>,
    secret: SecretRef,
    metadata_json: Option<String>,
    current_metadata_json: Option<&str>,
    change: TotpChange,
) -> Result<Option<String>, AppError>
where
    C: CryptoService + Sync,
{
    let mut object = parse_object(metadata_json.as_deref())?.unwrap_or_default();
    for key in [
        SEALED_METADATA_KEY,
        PERIOD_METADATA_KEY,
        DIGITS_METADATA_KEY,
    ] {
        object.remove(key);
    }
    let stored = match change {
        TotpChange::Clear => None,
        TotpChange::Set(config) => Some((
            seal(crypto, vault_key, secret, &config).await?,
            TotpDisplay {
                period: config.period(),
                digits: config.digits(),
            },
        )),
        TotpChange::Keep => {
            let current = Value::Object(parse_object(current_metadata_json)?.unwrap_or_default());
            current
                .get(SEALED_METADATA_KEY)
                .and_then(Value::as_str)
                .filter(|sealed| !sealed.is_empty())
                .map(str::to_string)
                .zip(display(&current))
        }
    };
    if let Some((sealed, shown)) = stored {
        object.insert(SEALED_METADATA_KEY.to_string(), Value::String(sealed));
        object.insert(PERIOD_METADATA_KEY.to_string(), shown.period.into());
        object.insert(DIGITS_METADATA_KEY.to_string(), shown.digits.into());
    }
    Ok(Some(Value::Object(object).to_string()))
}

/// Re-seals the TOTP of `metadata_json` from `source_key` to `target_key` for a vault move.
/// `Ok(None)` when the metadata holds no TOTP and can be kept as is.
pub async fn reseal_for_move<C>(
    crypto: &C,
    source_key: &SecretBox<Vec<u8>>,
    source: SecretRef,
    target_key: &SecretBox<Vec<u8>>,
    target: SecretRef,
    metadata_json: Option<&str>,
) -> Result<Option<String>, AppError>
where
    C: CryptoService + Sync,
{
    let Some(mut object) = parse_object(metadata_json)? else {
        return Ok(None);
    };
    let Some(sealed) = object
        .get(SEALED_METADATA_KEY)
        .and_then(Value::as_str)
        .filter(|sealed| !sealed.is_empty())
    else {
        return Ok(None);
    };
    let config = open(crypto, source_key, source, sealed).await?;
    object.insert(
        SEALED_METADATA_KEY.to_string(),
        Value::String(seal(crypto, target_key, target, &config).await?),
    );
    Ok(Some(Value::Object(object).to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::crypto_service::CryptoServiceImpl;

    /// RFC 6238 appendix B seeds, base32-encoded.
    const SEED_SHA1: &str = "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ";
    const SEED_SHA256: &str = "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQGEZA";
    const SEED_SHA512: &str = "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQGEZDGNA";

    const SECRET: SecretRef = SecretRef {
        secret_id: uuid::Uuid::from_u128(1),
        vault_id: uuid::Uuid::from_u128(2),
    };
    /// The same secret after a move to another vault.
    const MOVED: SecretRef = SecretRef {
        secret_id: uuid::Uuid::from_u128(1),
        vault_id: uuid::Uuid::from_u128(3),
    };

    fn block_on(
        test: impl std::future::Future<Output = Result<(), AppError>>,
    ) -> Result<(), AppError> {
        tokio::runtime::Builder::new_current_thread()
            .build()?
            .block_on(test)
    }

    fn key(byte: u8) -> SecretBox<Vec<u8>> {
        SecretBox::new(Box::new(vec![byte; 32]))
    }

    fn config(input: &str) -> Result<TotpConfig, AppError> {
        TotpConfig::parse(input).map_err(|error| AppError::Validation(error.to_string()))
    }

    /// Algorithm, seed and (time, expected code) pairs.
    type Vectors = (&'static str, &'static str, [(u64, &'static str); 3]);

    #[test]
    fn rfc_6238_vectors() -> Result<(), AppError> {
        let cases: [Vectors; 3] = [
            (
                "SHA1",
                SEED_SHA1,
                [
                    (59, "94287082"),
                    (1_111_111_109, "07081804"),
                    (20_000_000_000, "65353130"),
                ],
            ),
            (
                "SHA256",
                SEED_SHA256,
                [
                    (59, "46119246"),
                    (1_111_111_109, "68084774"),
                    (20_000_000_000, "77737706"),
                ],
            ),
            (
                "SHA512",
                SEED_SHA512,
                [
                    (59, "90693936"),
                    (1_111_111_109, "25091201"),
                    (20_000_000_000, "47863826"),
                ],
            ),
        ];
        for (algorithm, seed, vectors) in cases {
            let parsed = config(&format!(
                "otpauth://totp/Example:alice?secret={seed}&algorithm={algorithm}&digits=8&period=30"
            ))?;
            for (time, expected) in vectors {
                assert_eq!(
                    parsed.code_at(time).code(),
                    expected,
                    "{algorithm} at {time}"
                );
            }
        }
        Ok(())
    }

    #[test]
    fn base32_key_accepts_display_formatting() -> Result<(), AppError> {
        // 80-bit key, grouped and lower case as many sites display it.
        let grouped = config("jbsw y3dp ehpk 3pxp")?;
        let padded = config("JBSWY3DPEHPK3PXP====")?;
        assert_eq!(grouped.digits(), 6);
        assert_eq!(grouped.period(), 30);
        assert_eq!(grouped.code_at(59).code(), padded.code_at(59).code());
        assert_eq!(grouped.code_at(59).code().len(), 6);
        assert_eq!(grouped.to_input().as_str(), "JBSWY3DPEHPK3PXP");
        Ok(())
    }

    #[test]
    fn uri_secret_formatting_is_tolerated() -> Result<(), AppError> {
        let reference = config("JBSWY3DPEHPK3PXP")?.code_at(59);
        for uri in [
            "otpauth://totp/x?secret=jbswy3dpehpk3pxp",
            "otpauth://totp/x?secret=JBSWY3DPEHPK3PXP%3D%3D%3D%3D",
            "OTPAUTH://totp/x?secret=JBSWY3DPEHPK3PXP",
        ] {
            assert_eq!(config(uri)?.code_at(59).code(), reference.code(), "{uri}");
        }
        Ok(())
    }

    #[test]
    fn invalid_inputs_are_refused_without_echo() {
        let cases = [
            ("", TotpInputError::Empty),
            ("   ", TotpInputError::Empty),
            ("not base32 !", TotpInputError::Invalid),
            ("JBSWY3DP", TotpInputError::SecretTooShort),
            (
                "otpauth://hotp/x?secret=JBSWY3DPEHPK3PXP&counter=1",
                TotpInputError::Unsupported,
            ),
            (
                "otpauth://totp/x?secret=JBSWY3DPEHPK3PXP&digits=9",
                TotpInputError::Unsupported,
            ),
            (
                "otpauth://totp/x?secret=JBSWY3DPEHPK3PXP&period=0",
                TotpInputError::Unsupported,
            ),
            (
                "otpauth://totp/x?secret=JBSWY3DPEHPK3PXP&algorithm=MD5",
                TotpInputError::Unsupported,
            ),
            ("otpauth://totp/x?digits=6", TotpInputError::Invalid),
            (
                "https://example.com/?secret=JBSWY3DPEHPK3PXP",
                TotpInputError::Invalid,
            ),
        ];
        for (input, expected) in cases {
            assert_eq!(TotpConfig::parse(input).err(), Some(expected), "{input:?}");
            assert!(!expected.to_string().contains("JBSW"));
        }
    }

    #[test]
    fn uri_round_trips_through_the_stored_form() -> Result<(), AppError> {
        let parsed = config(
            "otpauth://totp/Example%20Site:alice%40example.com?secret=JBSWY3DPEHPK3PXP&issuer=Example%20Site&digits=8&period=60&algorithm=SHA256",
        )?;
        assert_eq!(parsed.issuer(), Some("Example Site"));
        let stored = parsed.to_uri();
        let reparsed = config(&stored)?;
        assert_eq!(reparsed.issuer(), Some("Example Site"));
        assert_eq!(reparsed.totp.account_name(), "alice@example.com");
        assert_eq!((reparsed.digits(), reparsed.period()), (8, 60));
        assert_eq!(reparsed.code_at(1_000).code(), parsed.code_at(1_000).code());
        assert_eq!(parsed.to_input().as_str(), stored.as_str());
        let countdown = parsed.code_at(1_000);
        assert_eq!(countdown.seconds_left(), 60 - 1_000 % 60);
        Ok(())
    }

    #[test]
    fn apply_change_seals_keeps_and_clears() -> Result<(), AppError> {
        block_on(async {
            let crypto = CryptoServiceImpl::default();
            let built = Some(r#"{"login":"alice","totp_sealed":"forged"}"#.to_string());
            let saved = apply_change(
                &crypto,
                &key(1),
                SECRET,
                built,
                None,
                TotpChange::Set(config(SEED_SHA1)?),
            )
            .await?
            .ok_or_else(|| AppError::Validation("no metadata".to_string()))?;
            assert!(!saved.contains(SEED_SHA1) && !saved.contains("forged"));
            let value: Value = serde_json::from_str(&saved)
                .map_err(|_| AppError::Validation("metadata".to_string()))?;
            assert!(has_totp(&value));
            assert_eq!(
                display(&value),
                Some(TotpDisplay {
                    period: 30,
                    digits: 6
                })
            );
            assert_eq!(value["login"], "alice");
            let opened = open_from_metadata(&crypto, &key(1), SECRET, Some(&saved))
                .await?
                .ok_or_else(|| AppError::Validation("no TOTP".to_string()))?;
            assert_eq!(
                opened.code_at(59).code(),
                config(SEED_SHA1)?.code_at(59).code()
            );

            let kept = apply_change(
                &crypto,
                &key(1),
                SECRET,
                Some(r#"{"login":"bob"}"#.to_string()),
                Some(&saved),
                TotpChange::Keep,
            )
            .await?;
            assert!(
                open_from_metadata(&crypto, &key(1), SECRET, kept.as_deref())
                    .await?
                    .is_some()
            );

            let kept_value: Value = serde_json::from_str(kept.as_deref().unwrap_or("{}"))
                .map_err(|_| AppError::Validation("metadata".to_string()))?;
            assert_eq!(kept_value[PERIOD_METADATA_KEY], 30);

            let cleared = apply_change(
                &crypto,
                &key(1),
                SECRET,
                None,
                Some(&saved),
                TotpChange::Clear,
            )
            .await?;
            assert_eq!(cleared.as_deref(), Some("{}"));
            let none = apply_change(&crypto, &key(1), SECRET, None, None, TotpChange::Keep).await?;
            assert_eq!(none.as_deref(), Some("{}"));
            Ok(())
        })
    }

    #[test]
    fn reseal_moves_the_totp_to_the_target_key() -> Result<(), AppError> {
        block_on(async {
            let crypto = CryptoServiceImpl::default();
            let source = format!(
                r#"{{"notes":"n","{SEALED_METADATA_KEY}":"{}"}}"#,
                seal(&crypto, &key(1), SECRET, &config(SEED_SHA1)?).await?
            );
            let moved =
                reseal_for_move(&crypto, &key(1), SECRET, &key(2), MOVED, Some(&source)).await?;
            assert!(
                open_from_metadata(&crypto, &key(2), MOVED, moved.as_deref())
                    .await?
                    .is_some()
            );
            assert!(
                open_from_metadata(&crypto, &key(1), SECRET, moved.as_deref())
                    .await
                    .is_err()
            );
            assert_eq!(
                reseal_for_move(
                    &crypto,
                    &key(1),
                    SECRET,
                    &key(2),
                    MOVED,
                    Some(r#"{"notes":"n"}"#)
                )
                .await?,
                None
            );
            Ok(())
        })
    }

    #[test]
    fn debug_output_is_redacted() -> Result<(), AppError> {
        let parsed = config(SEED_SHA1)?;
        assert_eq!(format!("{parsed:?}"), "TotpConfig(<redacted>)");
        let code = parsed.code_at(59);
        assert!(!format!("{code:?}").contains(code.code()));
        assert_eq!(format!("{:?}", TotpChange::Set(parsed)), "Set(<redacted>)");
        Ok(())
    }
}
