//! Encrypted values only open at the place they were written for.
//!
//! These tests play an attacker who can write to the database but knows no key: valid
//! ciphertexts are moved between rows, columns, JSON fields and backup files, then read through
//! the production services. They also cover the migration of databases older than the binding,
//! and check that an older value cannot come back once an account was migrated.

// `#[tokio::test]` expands to `Runtime::build().expect(..)`, which `disallowed_methods`
// reports here. Test code stays covered by `clippy::unwrap_used` / `clippy::expect_used`,
// enforced by `cargo clippy-secure` in CI.
#![allow(clippy::disallowed_methods)]

mod support;

use std::sync::Arc;

use aes_gcm::aead::consts::U12;
use aes_gcm::aead::{Aead, Payload};
use aes_gcm::{Aes256Gcm, KeyInit, Nonce};
use anyhow::Context as _;
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use heelonvault_core::errors::{AppError, RecoveryFailure};
use heelonvault_core::models::{BlobStorage, SecretType, UserRole, VaultShareRole};
use heelonvault_core::repositories::secret_repository::{SecretRepository, SqlxSecretRepository};
use heelonvault_core::repositories::user_repository::{
    SqlxUserRepository, UserKeyMaterialRepository, UserRepository,
};
use heelonvault_core::repositories::vault_repository::{SqlxVaultRepository, VaultRepository};
use heelonvault_core::services::aad::{AadContext, SealedField, SecretRef, is_bound};
use heelonvault_core::services::account_key::{ensure_recovery_key, open_with_recovery_phrase};
use heelonvault_core::services::audit_log_service::NoOpAuditLogService;
use heelonvault_core::services::auth_service::{
    AuthService, AuthServiceImpl, PasswordEnvelope, decode_password_envelope,
    encode_password_envelope,
};
use heelonvault_core::services::auto_backup::container::{self, AccountEnvelopes};
use heelonvault_core::services::backup_service::{BackupService, BackupServiceImpl};
use heelonvault_core::services::crypto_service::{CryptoService, CryptoServiceImpl};
use heelonvault_core::services::secret_service::{SecretService, SecretServiceImpl};
use heelonvault_core::services::ssh_passphrase::{self, PassphraseChange};
use heelonvault_core::services::totp_entry::{self, TotpChange, TotpConfig};
use heelonvault_core::services::totp_service::{SqliteTotpService, TotpService};
use heelonvault_core::services::user_service::{UserService, UserServiceImpl};
use heelonvault_core::services::vault_service::{VaultService, VaultServiceImpl};
use secrecy::{ExposeSecret, SecretBox, SecretString};
use sqlx::SqlitePool;
use support::legacy::{unbound_blob, unbound_versioned};
use support::{Account, PASSWORD, USERNAME, bootstrap_account, fast_crypto, secret};
use uuid::Uuid;
use zeroize::Zeroizing;

const VAULT_KEY: [u8; 32] = [7; 32];
const OTHER_VAULT_KEY: [u8; 32] = [8; 32];
/// RFC 4226 test key, never a real account's.
const TOTP_KEY: &str = "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ";
const PASSPHRASE: &str = "synthetic-passphrase";

type Auth = AuthServiceImpl<CryptoServiceImpl>;

fn key(bytes: &[u8]) -> SecretBox<Vec<u8>> {
    SecretBox::new(Box::new(bytes.to_vec()))
}

fn secrets(pool: &SqlitePool) -> impl SecretService + use<> {
    SecretServiceImpl::new(
        SqlxSecretRepository::new(pool.clone()),
        fast_crypto(),
        Arc::new(NoOpAuditLogService),
    )
}

fn vaults(pool: &SqlitePool) -> impl VaultService + use<> {
    VaultServiceImpl::new(
        SqlxVaultRepository::new(pool.clone()),
        SqlxVaultRepository::new(pool.clone()),
        SqlxUserRepository::new(pool.clone()),
        Arc::new(NoOpAuditLogService),
        fast_crypto(),
    )
}

/// Credentials as start-up loads them.
async fn auth(pool: &SqlitePool, user_id: Uuid, username: &str) -> anyhow::Result<Arc<Auth>> {
    let auth = Arc::new(AuthServiceImpl::new(fast_crypto()));
    let envelope = SqlxUserRepository::new(pool.clone())
        .get_password_envelope_by_user_id(user_id)
        .await?
        .context("password envelope")?;
    auth.upsert_password_envelope(username, user_id, envelope)
        .await?;
    Ok(auth)
}

fn users(pool: &SqlitePool, auth: Arc<Auth>) -> impl UserService + use<> {
    UserServiceImpl::new(
        SqlxUserRepository::new(pool.clone()),
        SqlxVaultRepository::new(pool.clone()),
        SqlxVaultRepository::new(pool.clone()),
        SqlxSecretRepository::new(pool.clone()),
        auth,
        fast_crypto(),
    )
}

/// The part of the login that moves an account to the current formats.
async fn log_in(pool: &SqlitePool, user_id: Uuid) -> anyhow::Result<Option<Vec<u8>>> {
    let auth = auth(pool, user_id, USERNAME).await?;
    let upgraded = users(pool, auth)
        .upgrade_legacy_credentials(USERNAME, secret(PASSWORD))
        .await?;
    Ok(upgraded.map(|key| key.expose_secret().clone()))
}

async fn verify_totp(account: &Account, code: &str) -> anyhow::Result<bool> {
    let auth = auth(&account.pool, account.user_id, USERNAME).await?;
    let service: SqliteTotpService<Auth, CryptoServiceImpl> =
        SqliteTotpService::new(account.pool.clone(), auth, fast_crypto(), "HeelonVault");
    Ok(service
        .verify_login_totp(USERNAME, secret(PASSWORD), code)
        .await?)
}

fn login_code() -> anyhow::Result<String> {
    Ok(TotpConfig::parse(TOTP_KEY)?
        .current_code()?
        .code()
        .to_string())
}

/// Runs an attacker's or a fixture's statement, bound to `values` in order.
async fn set_blob(
    pool: &SqlitePool,
    sql: &'static str,
    blob: &[u8],
    id: Uuid,
) -> anyhow::Result<()> {
    let result = sqlx::query(sql)
        .bind(blob)
        .bind(id.to_string())
        .execute(pool)
        .await?;
    anyhow::ensure!(result.rows_affected() == 1, "nothing changed: {sql}");
    Ok(())
}

async fn get_blob(pool: &SqlitePool, sql: &'static str, id: Uuid) -> anyhow::Result<Vec<u8>> {
    Ok(sqlx::query_scalar(sql)
        .bind(id.to_string())
        .fetch_one(pool)
        .await?)
}

const GET_SECRET: &str = "SELECT secret_blob FROM secret_items WHERE id = ?1";
const SET_SECRET: &str = "UPDATE secret_items SET secret_blob = ?1 WHERE id = ?2";
const GET_VAULT_KEY: &str = "SELECT vault_key_envelope FROM vaults WHERE id = ?1";
const SET_VAULT_KEY: &str = "UPDATE vaults SET vault_key_envelope = ?1 WHERE id = ?2";
const GET_TOTP: &str = "SELECT totp_secret FROM users WHERE id = ?1";
const SET_TOTP: &str = "UPDATE users SET totp_secret = ?1 WHERE id = ?2";
const SET_PASSWORD_ENVELOPE: &str = "UPDATE users SET password_envelope = ?1 WHERE id = ?2";

/// The value was refused by AES-GCM itself, before any use of a plaintext.
fn is_authentication_failure<T>(result: &Result<T, AppError>) -> bool {
    matches!(result, Err(AppError::Crypto(message)) if message == "decryption failed")
}

/// The value was refused because it does not claim to be bound.
fn is_unbound_refusal<T>(result: &Result<T, AppError>) -> bool {
    matches!(result, Err(AppError::Crypto(message)) if message.contains("not bound"))
}

async fn enable_login_totp(account: &Account) -> anyhow::Result<()> {
    let blob = support::encrypt_with(
        &account.account_key,
        TOTP_KEY.as_bytes(),
        &AadContext::totp_secret(account.user_id),
    )
    .await?;
    set_blob(
        &account.pool,
        SET_TOTP,
        blob.expose_secret(),
        account.user_id,
    )
    .await
}

// ─── rows ───────────────────────────────────────────────────────────────────

#[tokio::test]
async fn a_secret_copied_to_another_row_is_refused() -> anyhow::Result<()> {
    let account = bootstrap_account().await?;
    let pool = &account.pool;
    let vault =
        support::create_vault(pool, account.user_id, &account.account_key, &VAULT_KEY).await?;
    let (a, blob_a) = support::insert_secret(pool, vault, &VAULT_KEY, b"value-a").await?;
    let (b, blob_b) = support::insert_secret(pool, vault, &VAULT_KEY, b"value-b").await?;

    set_blob(pool, SET_SECRET, &blob_a, b).await?;
    let opened = secrets(pool).get_secret(b, key(&VAULT_KEY)).await;
    assert!(is_authentication_failure(&opened), "got {opened:?}");

    // The same ciphertexts open in their own rows.
    set_blob(pool, SET_SECRET, &blob_b, b).await?;
    for (id, expected) in [(a, b"value-a"), (b, b"value-b")] {
        let opened = secrets(pool).get_secret(id, key(&VAULT_KEY)).await?;
        assert_eq!(opened.secret_value.expose_secret().as_slice(), expected);
    }
    Ok(())
}

#[tokio::test]
async fn a_secret_moved_to_another_vault_by_hand_is_refused() -> anyhow::Result<()> {
    let account = bootstrap_account().await?;
    let pool = &account.pool;
    // Two vaults with the same key, so that only the context tells them apart.
    let owner = account.user_id;
    let first = support::create_vault(pool, owner, &account.account_key, &VAULT_KEY).await?;
    let second = support::create_vault(pool, owner, &account.account_key, &VAULT_KEY).await?;
    let (id, _) = support::insert_secret(pool, first, &VAULT_KEY, b"value").await?;

    sqlx::query("UPDATE secret_items SET vault_id = ?1 WHERE id = ?2")
        .bind(second.to_string())
        .bind(id.to_string())
        .execute(pool)
        .await?;
    let opened = secrets(pool).get_secret(id, key(&VAULT_KEY)).await;
    assert!(is_authentication_failure(&opened), "got {opened:?}");

    // The move of the application encrypts the value again for its new place.
    let (id, _) = support::insert_secret(pool, first, &VAULT_KEY, b"value").await?;
    secrets(pool)
        .move_secret(id, second, key(&VAULT_KEY), key(&VAULT_KEY))
        .await?;
    let opened = secrets(pool).get_secret(id, key(&VAULT_KEY)).await?;
    assert_eq!(opened.secret_value.expose_secret().as_slice(), b"value");
    Ok(())
}

#[tokio::test]
async fn a_vault_key_copied_to_another_vault_is_refused() -> anyhow::Result<()> {
    let account = bootstrap_account().await?;
    let pool = &account.pool;
    let owner = account.user_id;
    let first = support::create_vault(pool, owner, &account.account_key, &VAULT_KEY).await?;
    let second = support::create_vault(pool, owner, &account.account_key, &OTHER_VAULT_KEY).await?;
    let open = |vault| {
        let vaults = vaults(pool);
        let account_key = key(&account.account_key);
        async move { vaults.open_vault_for_user(owner, vault, account_key).await }
    };
    assert_eq!(open(second).await?.expose_secret(), &OTHER_VAULT_KEY);

    let envelope = get_blob(pool, GET_VAULT_KEY, first).await?;
    set_blob(pool, SET_VAULT_KEY, &envelope, second).await?;

    let opened = open(second).await;
    assert!(is_authentication_failure(&opened), "got {opened:?}");
    assert_eq!(open(first).await?.expose_secret(), &VAULT_KEY);
    Ok(())
}

#[tokio::test]
async fn a_password_envelope_copied_to_another_account_is_refused() -> anyhow::Result<()> {
    let account = bootstrap_account().await?;
    let other = Uuid::new_v4();
    SqlxUserRepository::new(account.pool.clone())
        .create_user_db(other, "other", &UserRole::Admin)
        .await?;
    let envelope = SqlxUserRepository::new(account.pool.clone())
        .get_password_envelope_by_user_id(account.user_id)
        .await?
        .context("envelope")?;
    set_blob(
        &account.pool,
        SET_PASSWORD_ENVELOPE,
        envelope.expose_secret(),
        other,
    )
    .await?;

    let as_other = auth(&account.pool, other, "other").await?;
    assert!(!as_other.verify_password("other", secret(PASSWORD)).await?);
    let as_owner = auth(&account.pool, account.user_id, USERNAME).await?;
    assert!(as_owner.verify_password(USERNAME, secret(PASSWORD)).await?);
    Ok(())
}

// ─── columns and JSON fields ────────────────────────────────────────────────

#[tokio::test]
async fn the_login_totp_and_a_vault_key_do_not_stand_in_for_each_other() -> anyhow::Result<()> {
    let account = bootstrap_account().await?;
    let pool = &account.pool;
    let owner = account.user_id;
    let vault = support::create_vault(pool, owner, &account.account_key, &VAULT_KEY).await?;
    enable_login_totp(&account).await?;
    // Both are encrypted under the account key.
    let totp = get_blob(pool, GET_TOTP, owner).await?;
    let envelope = get_blob(pool, GET_VAULT_KEY, vault).await?;

    set_blob(pool, SET_VAULT_KEY, &totp, vault).await?;
    let opened = vaults(pool)
        .open_vault_for_user(owner, vault, key(&account.account_key))
        .await;
    assert!(is_authentication_failure(&opened), "got {opened:?}");

    let code = login_code()?;
    set_blob(pool, SET_TOTP, &envelope, owner).await?;
    assert!(!verify_totp(&account, &code).await?);
    set_blob(pool, SET_TOTP, &totp, owner).await?;
    assert!(verify_totp(&account, &login_code()?).await?);
    Ok(())
}

#[tokio::test]
async fn a_current_password_and_its_history_do_not_stand_in_for_each_other() -> anyhow::Result<()> {
    let account = bootstrap_account().await?;
    let pool = &account.pool;
    let vault =
        support::create_vault(pool, account.user_id, &account.account_key, &VAULT_KEY).await?;
    let (id, first) = support::insert_secret(pool, vault, &VAULT_KEY, b"first-password").await?;
    let service = secrets(pool);
    let update = |value: &'static str| {
        service.update_secret(
            id,
            None,
            None,
            None,
            None,
            Some(secret(value)),
            key(&VAULT_KEY),
            None,
        )
    };
    update("second-password").await?;
    assert!(matches!(
        update("first-password").await,
        Err(AppError::PasswordReused)
    ));

    // Restoring the previous password by hand, from either place, is refused.
    let history = SqlxSecretRepository::new(pool.clone())
        .password_history(id)
        .await?;
    let previous = history.first().context("history")?.expose_secret().clone();
    assert_ne!(previous, first, "encrypted again for the history");
    let current = get_blob(pool, GET_SECRET, id).await?;
    set_blob(pool, SET_SECRET, &previous, id).await?;
    let opened = service.get_secret(id, key(&VAULT_KEY)).await;
    assert!(is_authentication_failure(&opened), "got {opened:?}");
    set_blob(pool, SET_SECRET, &current, id).await?;

    set_blob(
        pool,
        "UPDATE password_history SET encrypted_secret_blob = ?1 WHERE secret_id = ?2",
        &current,
        id,
    )
    .await?;
    assert!(is_authentication_failure(&update("third-password").await));
    Ok(())
}

#[tokio::test]
async fn sealed_metadata_fields_are_not_interchangeable() -> anyhow::Result<()> {
    let crypto = fast_crypto();
    let vault_key = key(&VAULT_KEY);
    let item = SecretRef::new(Uuid::new_v4(), Uuid::new_v4());
    let passphrase = ssh_passphrase::seal(&crypto, &vault_key, item, PASSPHRASE).await?;
    let totp = totp_entry::seal(&crypto, &vault_key, item, &TotpConfig::parse(TOTP_KEY)?).await?;

    // Between the two JSON keys of one secret.
    let as_totp = totp_entry::open(&crypto, &vault_key, item, &passphrase).await;
    assert!(is_authentication_failure(&as_totp), "got {as_totp:?}");
    let as_passphrase = ssh_passphrase::open(&crypto, &vault_key, item, &totp).await;
    assert!(is_authentication_failure(&as_passphrase));

    // Between two secrets, and between two vaults.
    for elsewhere in [
        SecretRef::new(Uuid::new_v4(), item.vault_id),
        SecretRef::new(item.secret_id, Uuid::new_v4()),
    ] {
        let moved = ssh_passphrase::open(&crypto, &vault_key, elsewhere, &passphrase).await;
        assert!(is_authentication_failure(&moved));
        let moved = totp_entry::open(&crypto, &vault_key, elsewhere, &totp).await;
        assert!(is_authentication_failure(&moved));
    }

    // The value of the secret, under the same key, in place of a sealed field.
    let value = AadContext::secret_blob(item, BlobStorage::Inline);
    let value = support::encrypt_with(&VAULT_KEY, b"value", &value).await?;
    let value = STANDARD.encode(value.expose_secret());
    let opened = ssh_passphrase::open(&crypto, &vault_key, item, &value).await;
    assert!(is_authentication_failure(&opened));

    let opened = ssh_passphrase::open(&crypto, &vault_key, item, &passphrase).await?;
    assert_eq!(opened.as_str(), PASSPHRASE);
    Ok(())
}

/// A plaintext that is not text tells which check ran first: the text conversion reports it for
/// the right context, and is never reached for a wrong one.
#[tokio::test]
async fn authentication_fails_before_any_text_conversion() -> anyhow::Result<()> {
    let crypto = fast_crypto();
    let item = SecretRef::new(Uuid::new_v4(), Uuid::new_v4());
    let context = AadContext::metadata_field(item, SealedField::SshPassphrase);
    let sealed = support::encrypt_with(&VAULT_KEY, &[0xFF, 0xFE, 0x9F], &context).await?;
    let sealed = STANDARD.encode(sealed.expose_secret());

    let right = ssh_passphrase::open(&crypto, &key(&VAULT_KEY), item, &sealed).await;
    assert!(matches!(&right, Err(AppError::Crypto(message)) if message.contains("UTF-8")));

    let elsewhere = SecretRef::new(Uuid::new_v4(), item.vault_id);
    let wrong = ssh_passphrase::open(&crypto, &key(&VAULT_KEY), elsewhere, &sealed).await;
    assert!(is_authentication_failure(&wrong));
    Ok(())
}

// ─── backup files ───────────────────────────────────────────────────────────

fn raw_open(key: &[u8], nonce: &[u8], ciphertext: &[u8], aad: &[u8]) -> anyhow::Result<bool> {
    let nonce: [u8; 12] = nonce.try_into()?;
    let nonce: Nonce<U12> = nonce.into();
    let msg = ciphertext;
    Ok(Aes256Gcm::new_from_slice(key)?
        .decrypt(&nonce, Payload { msg, aad })
        .is_ok())
}

fn raw_seal(key: &[u8], plaintext: &[u8], aad: &[u8]) -> anyhow::Result<Vec<u8>> {
    let nonce: Nonce<U12> = [0x24; 12].into();
    let ciphertext = Aes256Gcm::new_from_slice(key)?
        .encrypt(
            &nonce,
            Payload {
                msg: plaintext,
                aad,
            },
        )
        .map_err(|_| anyhow::anyhow!("encrypt"))?;
    let mut blob = vec![0x24; 12];
    blob.extend_from_slice(&ciphertext);
    Ok(blob)
}

/// `magic (4) || version (2) || header length (u32 LE) || header`, common to both containers.
fn split_container(bytes: &[u8]) -> anyhow::Result<(&[u8], serde_json::Value, &[u8])> {
    let length = u32::from_le_bytes(bytes[6..10].try_into()?) as usize;
    let (prefix, ciphertext) = bytes.split_at(10 + length);
    Ok((prefix, serde_json::from_slice(&prefix[10..])?, ciphertext))
}

fn field(header: &serde_json::Value, name: &str) -> anyhow::Result<Vec<u8>> {
    Ok(STANDARD.decode(header[name].as_str().context("header field")?)?)
}

/// `nonce || ciphertext` as it is, and dressed as a value of the database.
fn as_database_values(blob: &[u8]) -> [Vec<u8>; 2] {
    let mut dressed = b"HVRB\x01".to_vec();
    dressed.extend_from_slice(blob);
    [blob.to_vec(), dressed]
}

#[tokio::test]
async fn an_automatic_backup_and_the_database_do_not_accept_each_others_values()
-> anyhow::Result<()> {
    let account = bootstrap_account().await?;
    let pool = &account.pool;
    let owner = account.user_id;
    let vault = support::create_vault(pool, owner, &account.account_key, &VAULT_KEY).await?;
    let envelope = get_blob(pool, GET_VAULT_KEY, vault).await?;
    let users = SqlxUserRepository::new(pool.clone());
    let account_key = key(&account.account_key);
    let backup = container::seal(
        b"SQLite format 3\0synthetic",
        &account_key,
        &AccountEnvelopes::new(
            owner,
            users
                .get_password_envelope_by_user_id(owner)
                .await?
                .context("envelope")?,
            users.get_recovery_key_envelope(owner).await?,
        ),
        time::OffsetDateTime::now_utc(),
    )?;
    container::open_with_account_key(&backup, &account_key)?;
    let (prefix, header, payload) = split_container(&backup)?;

    // The data key of the backup is wrapped with the very key that wraps the vault keys, and
    // has the same length: in the place of a vault key, only the context can refuse it.
    let mut wrapped = field(&header, "wrap_nonce_b64")?;
    wrapped.extend(field(&header, "wrapped_key_b64")?);
    let mut content = field(&header, "payload_nonce_b64")?;
    content.extend_from_slice(payload);
    for value in as_database_values(&wrapped)
        .into_iter()
        .chain(as_database_values(&content))
    {
        set_blob(pool, SET_VAULT_KEY, &value, vault).await?;
        let opened = vaults(pool)
            .open_vault_for_user(owner, vault, key(&account.account_key))
            .await;
        assert!(
            opened.is_err(),
            "a value of the backup opened as a vault key"
        );
    }

    // The other way: a vault key in the header, as the data key.
    let mut forged = header.clone();
    forged["wrap_nonce_b64"] = STANDARD.encode(&envelope[5..17]).into();
    forged["wrapped_key_b64"] = STANDARD.encode(&envelope[17..]).into();
    let forged = serde_json::to_vec(&forged)?;
    let mut bytes = prefix[..6].to_vec();
    bytes.extend_from_slice(&u32::try_from(forged.len())?.to_le_bytes());
    bytes.extend_from_slice(&forged);
    bytes.extend_from_slice(payload);
    assert!(container::read_info(&bytes).is_ok(), "still a valid header");
    assert!(matches!(
        container::open_with_account_key(&bytes, &account_key),
        Err(AppError::Recovery(
            RecoveryFailure::WrongPhraseOrAlteredFile
        ))
    ));
    Ok(())
}

/// The keys of a `.hvb` are derived from the phrase and never protect a database value. The
/// test gives both sides the same key, so that nothing but the associated data differs.
#[tokio::test]
async fn a_manual_backup_and_the_database_do_not_accept_each_others_values() -> anyhow::Result<()> {
    let account = bootstrap_account().await?;
    let pool = &account.pool;
    let vault =
        support::create_vault(pool, account.user_id, &account.account_key, &VAULT_KEY).await?;
    let (id, blob) = support::insert_secret(pool, vault, &VAULT_KEY, b"value").await?;
    let path = account.dir.path().join("export.hvb");
    BackupServiceImpl::new().export_hvb_with_recovery_key(
        &account.db_path,
        &path,
        &account.recovery_phrase,
    )?;
    let exported = std::fs::read(&path)?;
    let (prefix, header, payload) = split_container(&exported)?;

    // The real payload, then the same construction under the key of the vault.
    let mut real = field(&header, "nonce_b64")?;
    real.extend_from_slice(payload);
    let same_key = raw_seal(&VAULT_KEY, b"value", prefix)?;
    assert!(raw_open(
        &VAULT_KEY,
        &same_key[..12],
        &same_key[12..],
        prefix
    )?);
    for value in as_database_values(&real)
        .into_iter()
        .chain(as_database_values(&same_key))
    {
        set_blob(pool, SET_SECRET, &value, id).await?;
        assert!(
            secrets(pool).get_secret(id, key(&VAULT_KEY)).await.is_err(),
            "a value of the backup opened as a secret"
        );
    }

    // The other way: a secret of the database, opened as the content of the backup.
    assert!(!raw_open(&VAULT_KEY, &blob[5..17], &blob[17..], prefix)?);
    let own = AadContext::secret_blob(SecretRef::new(id, vault), BlobStorage::Inline).to_bytes();
    assert!(raw_open(&VAULT_KEY, &blob[5..17], &blob[17..], &own)?);
    Ok(())
}

// ─── older values ───────────────────────────────────────────────────────────

/// An account as the previous format stored it: the same keys, no context anywhere.
struct OlderAccount {
    account: Account,
    vault: Uuid,
    deleted_vault: Uuid,
    password: Uuid,
    ssh_key: Uuid,
    document: Uuid,
    trashed: Uuid,
    in_deleted_vault: Uuid,
}

const VALUES: [(&str, &[u8]); 5] = [
    ("password", b"current-password"),
    ("ssh_key", b"-----BEGIN SYNTHETIC KEY-----"),
    ("secure_document", b"document content"),
    ("api_token", b"token in the trash"),
    ("api_token", b"token in a deleted vault"),
];
const PREVIOUS_PASSWORD: &str = "previous-password";
const MODIFIED_AT: &str = "2025-01-02 03:04:05";

async fn older_secret(
    pool: &SqlitePool,
    vault: Uuid,
    (kind, value): (&str, &[u8]),
    metadata: Option<String>,
) -> anyhow::Result<Uuid> {
    let id = Uuid::new_v4();
    let blob = unbound_blob(&VAULT_KEY, value)?;
    let (storage, column) = match kind {
        "secure_document" => ("file", "file_blob_ref"),
        _ => ("inline", "secret_blob"),
    };
    let mut insert = sqlx::QueryBuilder::new(format!(
        "INSERT INTO secret_items
         (id, vault_id, secret_type, title, metadata_json, blob_storage, modified_at, {column}) "
    ));
    insert.push_values([()], |mut row, ()| {
        row.push_bind(id.to_string())
            .push_bind(vault.to_string())
            .push_bind(kind)
            .push_bind("entry")
            .push_bind(metadata.as_deref())
            .push_bind(storage)
            .push_bind(MODIFIED_AT)
            .push_bind(blob.expose_secret().as_slice());
    });
    insert.build().execute(pool).await?;
    Ok(id)
}

fn older_sealed(name: &str, value: &str) -> anyhow::Result<String> {
    let sealed = STANDARD.encode(unbound_versioned(&VAULT_KEY, value.as_bytes())?.expose_secret());
    Ok(serde_json::json!({ "login": "alice", name: sealed }).to_string())
}

/// The account-key envelope of the previous version, which was not bound to the account.
async fn older_password_envelope(account_key: &[u8]) -> anyhow::Result<SecretBox<Vec<u8>>> {
    let crypto = fast_crypto();
    let salt = crypto.generate_kdf_salt().await?;
    let kek = crypto
        .derive_key(&SecretString::new(PASSWORD.into()), &salt)
        .await?;
    Ok(encode_password_envelope(
        &PasswordEnvelope::UnboundAccountKey {
            salt,
            wrapped_account_key: unbound_blob(kek.expose_secret(), account_key)?,
        },
    ))
}

async fn older_vault(pool: &SqlitePool, owner: Uuid, owner_key: &[u8]) -> anyhow::Result<Uuid> {
    let vault = support::create_vault(pool, owner, owner_key, &VAULT_KEY).await?;
    let envelope = unbound_blob(owner_key, &VAULT_KEY)?;
    set_blob(pool, SET_VAULT_KEY, envelope.expose_secret(), vault).await?;
    Ok(vault)
}

/// Fills the database of `account` as the previous version did, everything under `owner_key`.
async fn older_records(account: Account, owner_key: &[u8]) -> anyhow::Result<OlderAccount> {
    let pool = &account.pool;
    let owner = account.user_id;
    let vault = older_vault(pool, owner, owner_key).await?;
    let deleted_vault = older_vault(pool, owner, owner_key).await?;

    let metadata = older_sealed(
        "totp_sealed",
        &format!("otpauth://totp/?secret={TOTP_KEY}&algorithm=SHA1&digits=6&period=30"),
    )?;
    let password = older_secret(pool, vault, VALUES[0], Some(metadata)).await?;
    let previous = unbound_blob(&VAULT_KEY, PREVIOUS_PASSWORD.as_bytes())?;
    sqlx::query("INSERT INTO password_history (secret_id, encrypted_secret_blob) VALUES (?1, ?2)")
        .bind(password.to_string())
        .bind(previous.expose_secret().as_slice())
        .execute(pool)
        .await?;
    let metadata = older_sealed("ssh_passphrase_sealed", PASSPHRASE)?;
    let ssh_key = older_secret(pool, vault, VALUES[1], Some(metadata)).await?;
    let document = older_secret(pool, vault, VALUES[2], None).await?;
    let trashed = older_secret(pool, vault, VALUES[3], None).await?;
    secrets(pool).soft_delete(trashed).await?;
    let in_deleted_vault = older_secret(pool, deleted_vault, VALUES[4], None).await?;
    secrets(pool).soft_delete(in_deleted_vault).await?;
    SqlxVaultRepository::new(pool.clone())
        .delete_vault(deleted_vault)
        .await?;

    let totp = unbound_blob(owner_key, TOTP_KEY.as_bytes())?;
    set_blob(pool, SET_TOTP, totp.expose_secret(), owner).await?;
    Ok(OlderAccount {
        account,
        vault,
        deleted_vault,
        password,
        ssh_key,
        document,
        trashed,
        in_deleted_vault,
    })
}

async fn older_account() -> anyhow::Result<OlderAccount> {
    let account = bootstrap_account().await?;
    let envelope = older_password_envelope(&account.account_key).await?;
    set_blob(
        &account.pool,
        SET_PASSWORD_ENVELOPE,
        envelope.expose_secret(),
        account.user_id,
    )
    .await?;
    let account_key = account.account_key.clone();
    older_records(account, &account_key).await
}

async fn stored_envelope(pool: &SqlitePool, user_id: Uuid) -> anyhow::Result<PasswordEnvelope> {
    let envelope = SqlxUserRepository::new(pool.clone())
        .get_password_envelope_by_user_id(user_id)
        .await?
        .context("envelope")?;
    Ok(decode_password_envelope(&envelope)?)
}

/// Every encrypted column of the database, read directly.
async fn unbound_values(pool: &SqlitePool) -> anyhow::Result<Vec<String>> {
    let rows: Vec<(String, Vec<u8>)> = sqlx::query_as(
        "SELECT 'vaults.vault_key_envelope', vault_key_envelope FROM vaults
           WHERE vault_key_envelope IS NOT NULL
         UNION ALL SELECT 'vault_key_shares.key_envelope', key_envelope FROM vault_key_shares
         UNION ALL SELECT 'secret_items.' || secret_type, COALESCE(secret_blob, file_blob_ref)
           FROM secret_items
         UNION ALL SELECT 'password_history', encrypted_secret_blob FROM password_history
         UNION ALL SELECT 'users.totp_secret', totp_secret FROM users
           WHERE totp_secret IS NOT NULL
         UNION ALL SELECT 'users.recovery_phrase_envelope', recovery_phrase_envelope FROM users
           WHERE recovery_phrase_envelope IS NOT NULL",
    )
    .fetch_all(pool)
    .await?;
    let mut unbound: Vec<String> = rows
        .into_iter()
        .filter(|(_, blob)| !is_bound(blob))
        .map(|(name, _)| name)
        .collect();
    let metadata: Vec<String> = sqlx::query_scalar(
        "SELECT metadata_json FROM secret_items WHERE metadata_json IS NOT NULL",
    )
    .fetch_all(pool)
    .await?;
    for raw in metadata {
        let object: serde_json::Value = serde_json::from_str(&raw)?;
        for sealed in SealedField::ALL {
            if let Some(value) = object[sealed.json_key()].as_str()
                && !is_bound(&STANDARD.decode(value)?)
            {
                unbound.push(sealed.json_key().to_string());
            }
        }
    }
    Ok(unbound)
}

impl OlderAccount {
    async fn metadata(&self, id: Uuid) -> anyhow::Result<String> {
        Ok(
            sqlx::query_scalar("SELECT metadata_json FROM secret_items WHERE id = ?1")
                .bind(id.to_string())
                .fetch_one(&self.account.pool)
                .await?,
        )
    }

    /// Everything the account held is still readable through the services.
    async fn assert_readable(&self, account_key: &[u8]) -> anyhow::Result<()> {
        let pool = &self.account.pool;
        let owner = self.account.user_id;
        let service = secrets(pool);
        let vault_key = vaults(pool)
            .open_vault_for_user(owner, self.vault, key(account_key))
            .await?;
        assert_eq!(vault_key.expose_secret(), &VAULT_KEY);

        // Restoring brings the secret back, and its vault with it.
        service.restore_secret(self.trashed, self.vault).await?;
        service
            .restore_secret(self.in_deleted_vault, self.deleted_vault)
            .await?;
        let deleted_key = vaults(pool)
            .open_vault_for_user(owner, self.deleted_vault, key(account_key))
            .await?;
        assert_eq!(deleted_key.expose_secret(), &VAULT_KEY);

        let ids = [
            self.password,
            self.ssh_key,
            self.document,
            self.trashed,
            self.in_deleted_vault,
        ];
        for (id, (_, value)) in ids.into_iter().zip(VALUES) {
            let opened = service.get_secret(id, key(&VAULT_KEY)).await?;
            assert_eq!(opened.secret_value.expose_secret().as_slice(), value);
        }

        let crypto = fast_crypto();
        let raw = self.metadata(self.ssh_key).await?;
        let item = SecretRef::new(self.ssh_key, self.vault);
        let opened =
            ssh_passphrase::open_from_metadata(&crypto, &key(&VAULT_KEY), item, Some(&raw)).await?;
        assert_eq!(opened.as_deref().map(String::as_str), Some(PASSPHRASE));
        assert!(raw.contains("alice"), "clear metadata is kept");
        let raw = self.metadata(self.password).await?;
        let item = SecretRef::new(self.password, self.vault);
        let opened = totp_entry::open_from_metadata(&crypto, &key(&VAULT_KEY), item, Some(&raw))
            .await?
            .context("site TOTP")?;
        let expected = TotpConfig::parse(TOTP_KEY)?;
        assert_eq!(opened.code_at(59).code(), expected.code_at(59).code());

        // The history still prevents the reuse of a password.
        let reused = service
            .update_secret(
                self.password,
                None,
                Some(raw),
                None,
                None,
                Some(secret(PREVIOUS_PASSWORD)),
                key(&VAULT_KEY),
                None,
            )
            .await;
        assert!(matches!(reused, Err(AppError::PasswordReused)));
        Ok(())
    }
}

#[tokio::test]
async fn the_first_login_binds_every_older_value() -> anyhow::Result<()> {
    let older = older_account().await?;
    let pool = &older.account.pool;
    let owner = older.account.user_id;
    assert_eq!(unbound_values(pool).await?.len(), 11);

    // Before the login, an older value is refused rather than read without its context.
    let opened = secrets(pool)
        .get_secret(older.password, key(&VAULT_KEY))
        .await;
    assert!(is_unbound_refusal(&opened), "got {opened:?}");
    // The second factor is checked before the account can be migrated.
    assert!(verify_totp(&older.account, &login_code()?).await?);

    let session_key = log_in(pool, owner).await?.context("migrated")?;

    assert_eq!(session_key, older.account.account_key, "no key changed");
    assert_eq!(unbound_values(pool).await?, Vec::<String>::new());
    assert!(stored_envelope(pool, owner).await?.requires_bound_records());
    let modified: Vec<String> = sqlx::query_scalar("SELECT DISTINCT modified_at FROM secret_items")
        .fetch_all(pool)
        .await?;
    assert_eq!(modified, [MODIFIED_AT], "not an edit of the secrets");
    assert!(verify_totp(&older.account, &login_code()?).await?);
    older.assert_readable(&session_key).await?;

    // The next login has nothing left to do.
    assert!(log_in(pool, owner).await?.is_none());
    Ok(())
}

#[tokio::test]
async fn an_older_value_cannot_come_back_after_the_migration() -> anyhow::Result<()> {
    let older = older_account().await?;
    let pool = &older.account.pool;
    let owner = older.account.user_id;
    // What an attacker kept from an older copy of the database: valid values, right keys.
    let value = get_blob(pool, GET_SECRET, older.password).await?;
    let envelope = get_blob(pool, GET_VAULT_KEY, older.vault).await?;
    let totp = get_blob(pool, GET_TOTP, owner).await?;
    let metadata = older.metadata(older.ssh_key).await?;
    log_in(pool, owner).await?.context("migrated")?;

    for attempt in ["planted", "after another login"] {
        set_blob(pool, SET_SECRET, &value, older.password).await?;
        let opened = secrets(pool)
            .get_secret(older.password, key(&VAULT_KEY))
            .await;
        assert!(is_unbound_refusal(&opened), "{attempt}: {opened:?}");

        set_blob(pool, SET_VAULT_KEY, &envelope, older.vault).await?;
        let opened = vaults(pool)
            .open_vault_for_user(owner, older.vault, key(&older.account.account_key))
            .await;
        assert!(is_unbound_refusal(&opened), "{attempt}: {opened:?}");

        set_blob(pool, SET_TOTP, &totp, owner).await?;
        assert!(
            !verify_totp(&older.account, &login_code()?).await?,
            "{attempt}: older login TOTP accepted"
        );

        let opened = ssh_passphrase::open_from_metadata(
            &fast_crypto(),
            &key(&VAULT_KEY),
            SecretRef::new(older.ssh_key, older.vault),
            Some(&metadata),
        )
        .await;
        assert!(is_unbound_refusal(&opened), "{attempt}");

        // The login does not bind it either: the envelope says that was already done.
        assert!(log_in(pool, owner).await?.is_none());
        assert!(!is_bound(
            &get_blob(pool, GET_SECRET, older.password).await?
        ));
    }

    // Dressed as a bound value, it fails authentication.
    let [_, dressed] = as_database_values(&value);
    set_blob(pool, SET_SECRET, &dressed, older.password).await?;
    let opened = secrets(pool)
        .get_secret(older.password, key(&VAULT_KEY))
        .await;
    assert!(is_authentication_failure(&opened), "got {opened:?}");
    Ok(())
}

#[tokio::test]
async fn a_password_change_binds_the_older_values_too() -> anyhow::Result<()> {
    let older = older_account().await?;
    let pool = &older.account.pool;
    let owner = older.account.user_id;
    // A share left by the removed team feature opens nothing and must not block anything.
    let foreign_owner = Uuid::new_v4();
    SqlxUserRepository::new(pool.clone())
        .create_user_db(foreign_owner, "former-member", &UserRole::User)
        .await?;
    let foreign = support::create_vault(pool, foreign_owner, &[3; 32], &OTHER_VAULT_KEY).await?;
    sqlx::query("INSERT INTO teams (id, name, created_by) VALUES ('team', 'team', ?1)")
        .bind(owner.to_string())
        .execute(pool)
        .await?;
    sqlx::query(
        "INSERT INTO vault_key_shares (vault_id, user_id, key_envelope, granted_via_team)
         VALUES (?1, ?2, x'00112233', 'team')",
    )
    .bind(foreign.to_string())
    .bind(owner.to_string())
    .execute(pool)
    .await?;

    let session_key = users(pool, auth(pool, owner, USERNAME).await?)
        .change_master_password(owner, secret(PASSWORD), secret("another-long-password"))
        .await?;

    assert_eq!(
        unbound_values(pool).await?,
        ["vault_key_shares.key_envelope"],
        "only the abandoned team share is left"
    );
    older.assert_readable(session_key.expose_secret()).await
}

#[tokio::test]
async fn a_value_that_does_not_decrypt_is_left_as_it_is() -> anyhow::Result<()> {
    let older = older_account().await?;
    let pool = &older.account.pool;
    let lost = unbound_blob(&[0x55; 32], b"under a lost key")?;
    set_blob(pool, SET_SECRET, lost.expose_secret(), older.password).await?;

    log_in(pool, older.account.user_id)
        .await?
        .context("migrated")?;

    assert_eq!(
        &get_blob(pool, GET_SECRET, older.password).await?,
        lost.expose_secret()
    );
    assert_eq!(unbound_values(pool).await?, ["secret_items.password"]);
    let other = secrets(pool)
        .get_secret(older.document, key(&VAULT_KEY))
        .await?;
    assert_eq!(other.secret_value.expose_secret().as_slice(), VALUES[2].1);
    Ok(())
}

#[tokio::test]
async fn a_vault_that_does_not_open_keeps_the_account_from_claiming_to_be_bound()
-> anyhow::Result<()> {
    let older = older_account().await?;
    let pool = &older.account.pool;
    let owner = older.account.user_id;
    let broken = older_vault(pool, owner, &[0x66; 32]).await?;
    let before = get_blob(pool, GET_VAULT_KEY, broken).await?;

    let result = log_in(pool, owner).await;

    let error = result.err().context("the login reports the broken vault")?;
    assert!(matches!(
        error.downcast_ref::<AppError>(),
        Some(AppError::Recovery(RecoveryFailure::InconsistentKeyMaterial))
    ));
    assert!(!stored_envelope(pool, owner).await?.requires_bound_records());
    // Nothing is lost, and the other vaults stay usable in this session.
    assert_eq!(get_blob(pool, GET_VAULT_KEY, broken).await?, before);
    assert_eq!(unbound_values(pool).await?, ["vaults.vault_key_envelope"]);
    older.assert_readable(&older.account.account_key).await
}

/// An account of the oldest format, whose password envelope is the master key itself.
async fn oldest_account() -> anyhow::Result<(OlderAccount, Vec<u8>)> {
    let account = bootstrap_account().await?;
    let auth = AuthServiceImpl::new(fast_crypto());
    auth.create_user(USERNAME, secret(PASSWORD)).await?;
    let master_key = auth
        .derive_key_if_valid(USERNAME, secret(PASSWORD))
        .await?
        .context("master key")?
        .expose_secret()
        .clone();
    let envelope = auth.get_password_envelope(USERNAME).await?;
    set_blob(
        &account.pool,
        SET_PASSWORD_ENVELOPE,
        envelope.expose_secret(),
        account.user_id,
    )
    .await?;
    let phrase = unbound_versioned(
        &master_key,
        account.recovery_phrase.expose_secret().as_bytes(),
    )?;
    set_blob(
        &account.pool,
        "UPDATE users SET recovery_phrase_envelope = ?1, recovery_key_envelope = NULL
         WHERE id = ?2",
        phrase.expose_secret(),
        account.user_id,
    )
    .await?;
    let older = older_records(account, &master_key).await?;
    Ok((older, master_key))
}

#[tokio::test]
async fn the_oldest_format_moves_to_a_bound_account_key() -> anyhow::Result<()> {
    let (older, master_key) = oldest_account().await?;
    let pool = &older.account.pool;
    let owner = older.account.user_id;

    let account_key = log_in(pool, owner).await?.context("migrated")?;

    assert_ne!(account_key, master_key);
    assert_eq!(unbound_values(pool).await?, Vec::<String>::new());
    assert!(stored_envelope(pool, owner).await?.requires_bound_records());
    assert!(verify_totp(&older.account, &login_code()?).await?);
    // Includes a secret restored from a vault that was deleted before the migration.
    older.assert_readable(&account_key).await
}

#[tokio::test]
async fn a_multi_account_database_is_bound_at_each_login() -> anyhow::Result<()> {
    let (older, master_key) = oldest_account().await?;
    let pool = &older.account.pool;
    let owner = older.account.user_id;
    // A second account, which the first one's vault is shared with.
    let other = Uuid::new_v4();
    let other_key = [0x31; 32];
    SqlxUserRepository::new(pool.clone())
        .create_user_db(other, "other", &UserRole::User)
        .await?;
    SqlxVaultRepository::new(pool.clone())
        .insert_key_share(
            older.vault,
            other,
            support::encrypt_with(
                &other_key,
                &VAULT_KEY,
                &AadContext::vault_key_share(older.vault, other),
            )
            .await?,
            Some(owner),
            VaultShareRole::Read,
        )
        .await?;

    // The legacy envelope and the session key do not change, the values are bound.
    assert!(log_in(pool, owner).await?.is_none());
    assert!(!stored_envelope(pool, owner).await?.is_account_key());
    assert_eq!(unbound_values(pool).await?, Vec::<String>::new());
    older.assert_readable(&master_key).await?;
    let shared = vaults(pool)
        .open_vault_for_user(other, older.vault, key(&other_key))
        .await?;
    assert_eq!(shared.expose_secret(), &VAULT_KEY);

    // The share is not the owner's envelope: they do not replace each other.
    let envelope = get_blob(pool, GET_VAULT_KEY, older.vault).await?;
    set_blob(
        pool,
        "UPDATE vault_key_shares SET key_envelope = ?1 WHERE user_id = ?2",
        &envelope,
        other,
    )
    .await?;
    let opened = vaults(pool)
        .open_vault_for_user(other, older.vault, key(&master_key))
        .await;
    assert!(is_authentication_failure(&opened), "got {opened:?}");
    Ok(())
}

#[tokio::test]
async fn an_older_recovery_envelope_is_bound_when_the_phrase_is_typed() -> anyhow::Result<()> {
    let account = bootstrap_account().await?;
    let crypto = fast_crypto();
    let users = SqlxUserRepository::new(account.pool.clone());
    // `1 || salt || nonce || ciphertext`, under the key derived from the phrase.
    let salt = crypto.generate_kdf_salt().await?;
    let phrase = format!(
        "heelonvault/recovery-key/v1\n{}",
        account.recovery_phrase.expose_secret()
    );
    let kek = crypto
        .derive_key(&SecretString::new(phrase.into()), &salt)
        .await?;
    let mut envelope = vec![1_u8];
    envelope.extend_from_slice(salt.expose_secret());
    envelope.extend_from_slice(
        unbound_blob(kek.expose_secret(), &account.account_key)?.expose_secret(),
    );
    users
        .set_recovery_key_envelope(account.user_id, key(&envelope))
        .await?;

    let open = |user_id| {
        let users = &users;
        let crypto = &crypto;
        let phrase = &account.recovery_phrase;
        let owner = account.user_id;
        async move {
            let stored = users
                .get_recovery_key_envelope(owner)
                .await?
                .ok_or(AppError::Internal)?;
            open_with_recovery_phrase(crypto, user_id, phrase, &stored).await
        }
    };
    assert_eq!(
        open(account.user_id).await?.expose_secret(),
        &account.account_key
    );

    for resealed in [true, false] {
        let written = ensure_recovery_key(
            &users,
            &crypto,
            account.user_id,
            &key(&account.account_key),
            &account.recovery_phrase,
        )
        .await?;
        assert_eq!(written, resealed);
    }
    assert_eq!(
        open(account.user_id).await?.expose_secret(),
        &account.account_key
    );
    assert!(is_authentication_failure(&open(Uuid::new_v4()).await));
    Ok(())
}

// ─── values written today ───────────────────────────────────────────────────

/// What the editor does for a new secret: seal the fields for its id, then create it.
#[tokio::test]
async fn every_value_written_by_the_services_is_bound() -> anyhow::Result<()> {
    let account = bootstrap_account().await?;
    let pool = &account.pool;
    let owner = account.user_id;
    let vault = vaults(pool)
        .create_vault(owner, "Perso", key(&account.account_key))
        .await?
        .id;
    let vault_key = vaults(pool)
        .open_vault_for_user(owner, vault, key(&account.account_key))
        .await?;
    let copy = || key(vault_key.expose_secret());
    let crypto = fast_crypto();
    let service = secrets(pool);

    let ssh = SecretRef::new(Uuid::new_v4(), vault);
    let change = PassphraseChange::Set(Zeroizing::new(PASSPHRASE.to_string()));
    let metadata =
        ssh_passphrase::apply_change(&crypto, &vault_key, ssh, None, None, change).await?;
    let login = SecretRef::new(Uuid::new_v4(), vault);
    let change = TotpChange::Set(TotpConfig::parse(TOTP_KEY)?);
    let totp = totp_entry::apply_change(&crypto, &vault_key, login, None, None, change).await?;
    for (item, kind, metadata) in [
        (ssh, SecretType::SshKey, metadata),
        (login, SecretType::Password, totp),
        (
            SecretRef::new(Uuid::new_v4(), vault),
            SecretType::SecureDocument,
            None,
        ),
    ] {
        let created = service
            .create_secret_with_id(
                item.secret_id,
                vault,
                kind,
                None,
                metadata,
                None,
                None,
                secret("first value"),
                copy(),
            )
            .await?;
        assert_eq!(SecretRef::from(&created), item);
        service
            .update_secret(
                item.secret_id,
                None,
                created.metadata_json,
                None,
                None,
                Some(secret("second value")),
                copy(),
                None,
            )
            .await?;
        let opened = service.get_secret(item.secret_id, copy()).await?;
        assert_eq!(
            opened.secret_value.expose_secret().as_slice(),
            b"second value"
        );
    }
    enable_login_totp(&account).await?;

    assert_eq!(unbound_values(pool).await?, Vec::<String>::new());
    assert!(stored_envelope(pool, owner).await?.requires_bound_records());
    Ok(())
}
