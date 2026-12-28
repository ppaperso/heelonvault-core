// `#[tokio::test]` expands to `Runtime::build().expect(..)`, which `disallowed_methods`
// reports here. Test code stays covered by `clippy::unwrap_used` / `clippy::expect_used`,
// enforced by `cargo clippy-secure` in CI.
#![allow(clippy::disallowed_methods)]

//! Robustness under hostile input, checked with generated data rather than hand-picked cases:
//! every decoder of attacker-controllable bytes (database columns, backup files, PIN input)
//! returns an error instead of panicking, AES-GCM rejects any single-bit alteration, and large
//! payloads survive a round trip.

mod support;

use anyhow::Context as _;
use heelonvault_core::models::BlobStorage;
use heelonvault_core::services::aad::{
    AAD_VERSION, AadContext, BOUND_BLOB_MAGIC, SecretRef, open_blob,
};
use heelonvault_core::services::account_key::open_with_recovery_phrase;
use heelonvault_core::services::auth_service::{
    decode_password_envelope, unlock_password_envelope,
};
use heelonvault_core::services::backup_service::{BackupService, BackupServiceImpl};
use heelonvault_core::services::crypto_service::{
    CryptoService, CryptoServiceImpl, ENVELOPE_VERSION, EncryptedPayload, NONCE_LEN,
    decode_envelope,
};
use heelonvault_core::services::password_service::{PasswordService, PasswordServiceImpl};
use heelonvault_core::services::pin_cache_service::PinCache;
use proptest::prelude::*;
use proptest::test_runner::TestCaseError;
use secrecy::{ExposeSecret, SecretBox, SecretString};
use support::fast_crypto;
use uuid::Uuid;

/// The context of a secret value, as `SecretService` uses it.
fn context() -> AadContext {
    AadContext::secret_blob(
        SecretRef::new(Uuid::from_u128(0x51), Uuid::from_u128(0x52)),
        BlobStorage::Inline,
    )
}

/// Turns a failed setup step into a proptest failure instead of a panic.
fn setup<E: std::fmt::Debug>(step: &'static str) -> impl FnOnce(E) -> TestCaseError {
    move |error| TestCaseError::fail(format!("{step}: {error:?}"))
}

fn runtime() -> Result<tokio::runtime::Runtime, TestCaseError> {
    tokio::runtime::Builder::new_current_thread()
        .build()
        .map_err(setup("tokio runtime"))
}

fn boxed(bytes: &[u8]) -> SecretBox<Vec<u8>> {
    SecretBox::new(Box::new(bytes.to_vec()))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(512))]

    #[test]
    fn versioned_envelope_decoding_never_panics(bytes in proptest::collection::vec(any::<u8>(), 0..256)) {
        let result = decode_envelope(&bytes);
        let well_formed = bytes.len() > 1 + NONCE_LEN && bytes[0] == ENVELOPE_VERSION;
        prop_assert_eq!(result.is_ok(), well_formed);
    }

    #[test]
    fn a_forged_bound_value_never_opens(
        bytes in proptest::collection::vec(any::<u8>(), 0..256),
        marked in any::<bool>(),
    ) {
        let mut blob = Vec::new();
        if marked {
            blob.extend_from_slice(&BOUND_BLOB_MAGIC);
            blob.push(AAD_VERSION);
        }
        blob.extend_from_slice(&bytes);
        let opened = runtime()?.block_on(open_blob(
            &fast_crypto(),
            &boxed(&[0x11; 32]),
            &blob,
            &context(),
        ));
        prop_assert!(opened.is_err());
    }

    #[test]
    fn password_envelope_decoding_never_panics(bytes in proptest::collection::vec(any::<u8>(), 0..512)) {
        let _ = decode_password_envelope(&boxed(&bytes));
    }

    #[test]
    fn password_policy_never_panics_on_arbitrary_bytes(bytes in proptest::collection::vec(any::<u8>(), 0..512)) {
        let _ = PasswordServiceImpl::new().validate_password_policy(&boxed(&bytes));
    }

}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(96))]

    #[test]
    fn aes_gcm_round_trips_any_plaintext(
        plaintext in proptest::collection::vec(any::<u8>(), 0..8192),
        key in proptest::array::uniform32(any::<u8>()),
    ) {
        let crypto = CryptoServiceImpl::default();
        let decrypted = runtime()?.block_on(async {
            let payload = crypto.encrypt_with_aad(&boxed(&plaintext), &boxed(&key), &context()).await?;
            crypto.decrypt_with_aad(&payload, &boxed(&key), &context()).await
        });
        let decrypted = decrypted.map_err(setup("round trip"))?;
        prop_assert_eq!(decrypted.expose_secret(), &plaintext);
    }

    #[test]
    fn aes_gcm_rejects_any_single_bit_flip(
        plaintext in proptest::collection::vec(any::<u8>(), 1..512),
        bit in any::<prop::sample::Index>(),
    ) {
        let crypto = CryptoServiceImpl::default();
        let key = boxed(&[0x11; 32]);
        let runtime = runtime()?;
        let payload = runtime
            .block_on(crypto.encrypt_with_aad(&boxed(&plaintext), &key, &context()))
            .map_err(setup("encrypt"))?;
        let outcome = runtime.block_on(async {
            let mut bytes = payload.nonce.to_vec();
            bytes.extend_from_slice(payload.ciphertext.expose_secret());
            let position = bit.index(bytes.len() * 8);
            bytes[position / 8] ^= 1 << (position % 8);
            let mut nonce = [0_u8; NONCE_LEN];
            nonce.copy_from_slice(&bytes[..NONCE_LEN]);
            let altered = EncryptedPayload {
                nonce,
                ciphertext: boxed(&bytes[NONCE_LEN..]),
            };
            crypto.decrypt_with_aad(&altered, &key, &context()).await
        });
        prop_assert!(outcome.is_err(), "an altered payload must never decrypt");
    }

    #[test]
    fn aes_gcm_rejects_any_other_key(
        plaintext in proptest::collection::vec(any::<u8>(), 0..256),
        key in proptest::array::uniform32(any::<u8>()),
        other in proptest::array::uniform32(any::<u8>()),
    ) {
        prop_assume!(key != other);
        let crypto = CryptoServiceImpl::default();
        let runtime = runtime()?;
        let payload = runtime
            .block_on(crypto.encrypt_with_aad(&boxed(&plaintext), &boxed(&key), &context()))
            .map_err(setup("encrypt"))?;
        let outcome = runtime.block_on(crypto.decrypt_with_aad(&payload, &boxed(&other), &context()));
        prop_assert!(outcome.is_err());
    }
}

proptest! {
    // Each case runs Argon2id (the PIN cache uses production parameters); keep the count low.
    #![proptest_config(ProptestConfig::with_cases(24))]

    #[test]
    fn a_wrong_pin_never_releases_the_key(pin in "\\PC{0,16}") {
        let master_key = boxed(&[0x5A; 32]);
        let mut cache = PinCache::wrap(&master_key, "4821", Uuid::new_v4()).map_err(setup("wrap"))?;
        if pin != "4821" {
            prop_assert!(cache.try_unwrap(&pin).is_err());
        }
    }

    #[test]
    fn a_forged_recovery_key_envelope_never_opens(bytes in proptest::collection::vec(any::<u8>(), 0..160)) {
        let phrase = SecretString::new(
            "abandon ability able about above absent absorb abstract absurd abuse access accident".into(),
        );
        let result = runtime()?.block_on(open_with_recovery_phrase(&fast_crypto(), Uuid::from_u128(1), &phrase, &boxed(&bytes)));
        prop_assert!(result.is_err());
    }

    #[test]
    fn a_forged_password_envelope_never_unlocks(bytes in proptest::collection::vec(any::<u8>(), 5..200)) {
        if let Ok(envelope) = decode_password_envelope(&boxed(&bytes)) {
            let result = runtime()?.block_on(unlock_password_envelope(
                &fast_crypto(),
                Uuid::from_u128(1),
                &envelope,
                &SecretString::new("any-password".into()),
            ));
            // A forged legacy envelope carries its own "master key": only the account-key form
            // authenticates the password, so assert that one never opens.
            if envelope.is_account_key() {
                prop_assert!(!matches!(result, Ok(Some(_))));
            }
        }
    }

    #[test]
    fn importing_arbitrary_bytes_as_a_backup_fails_cleanly(bytes in proptest::collection::vec(any::<u8>(), 0..4096)) {
        let dir = tempfile::tempdir().map_err(setup("temp dir"))?;
        let hvb = dir.path().join("forged.hvb");
        let target = dir.path().join("restored.db");
        std::fs::write(&hvb, &bytes).map_err(setup("write forged backup"))?;
        let backup = BackupServiceImpl::new();
        let phrase = backup.generate_recovery_key().map_err(setup("phrase"))?.recovery_phrase;

        let result = backup.import_hvb_with_recovery_key(&hvb, &phrase, &target);

        prop_assert!(result.is_err());
        prop_assert!(!target.exists(), "a failed import must not leave a database behind");
    }
}

#[tokio::test]
async fn a_large_payload_round_trips_and_truncation_is_detected() -> anyhow::Result<()> {
    let crypto = CryptoServiceImpl::default();
    let key = boxed(&[0x42; 32]);
    let plaintext: Vec<u8> = (0..16 * 1024 * 1024_usize)
        .map(|index| (index % 251) as u8)
        .collect();

    let payload = crypto
        .encrypt_with_aad(&boxed(&plaintext), &key, &context())
        .await
        .context("encrypt 16 MiB")?;
    let decrypted = crypto
        .decrypt_with_aad(&payload, &key, &context())
        .await
        .context("decrypt")?;
    assert!(decrypted.expose_secret() == &plaintext);

    let ciphertext = payload.ciphertext.expose_secret();
    let truncated = EncryptedPayload {
        nonce: payload.nonce,
        ciphertext: boxed(&ciphertext[..ciphertext.len() - 1]),
    };
    assert!(
        crypto
            .decrypt_with_aad(&truncated, &key, &context())
            .await
            .is_err()
    );
    Ok(())
}

#[tokio::test]
async fn a_backup_truncated_at_any_point_is_rejected() -> anyhow::Result<()> {
    let account = support::bootstrap_account().await?;
    account.pool.close().await;
    let backup = BackupServiceImpl::new();
    let hvb = account.dir.path().join("export.hvb");
    backup
        .export_hvb_with_recovery_key(&account.db_path, &hvb, &account.recovery_phrase)
        .context("export")?;
    let full = std::fs::read(&hvb).context("read export")?;

    for length in [0, 1, 4, 8, 16, 64, full.len() / 2, full.len() - 1] {
        let truncated = account.dir.path().join(format!("truncated-{length}.hvb"));
        let target = account.dir.path().join(format!("restored-{length}.db"));
        std::fs::write(&truncated, &full[..length]).context("write truncated")?;

        let result =
            backup.import_hvb_with_recovery_key(&truncated, &account.recovery_phrase, &target);

        assert!(
            result.is_err(),
            "a backup cut at {length} bytes must be rejected"
        );
        assert!(!target.exists());
    }
    Ok(())
}
