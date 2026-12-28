// `#[tokio::test]` expands to `Runtime::build().expect(..)`, which `disallowed_methods`
// reports here. Test code stays covered by `clippy::unwrap_used` / `clippy::expect_used`,
// enforced by `cargo clippy-secure` in CI.
#![allow(clippy::disallowed_methods)]

//! Security tests for the complete decryption chain.
//! Verifies that the entire chain of decryption works correctly and that
//! omitting any step fails.

use anyhow::Context as _;
use heelonvault_core::models::BlobStorage;
use heelonvault_core::services::aad::{AadContext, SecretRef, open_blob, seal_blob};
use heelonvault_core::services::account_key::{
    generate_account_key, open_with_recovery_phrase, seal_with_recovery_phrase,
};
use heelonvault_core::services::auth_service::{
    PasswordEnvelope, decode_password_envelope, encode_password_envelope, unlock_password_envelope,
    wrap_account_key,
};
use heelonvault_core::services::crypto_service::{CryptoService, CryptoServiceImpl};
use secrecy::{ExposeSecret, SecretBox, SecretString};
use uuid::Uuid;

fn secret_context(secret_id: Uuid, vault_id: Uuid) -> AadContext {
    AadContext::secret_blob(SecretRef::new(secret_id, vault_id), BlobStorage::Inline)
}

/// Helper to create a complete test environment with user, vault, and secret.
/// Returns the password/recovery envelopes it built so callers reuse them instead of
/// re-deriving their own copies.
#[allow(clippy::type_complexity)]
async fn setup_complete_environment(
    crypto: &CryptoServiceImpl,
    password: &str,
    recovery_phrase: &str,
) -> anyhow::Result<(
    Uuid,
    Uuid,
    Uuid,
    SecretBox<Vec<u8>>,
    PasswordEnvelope,
    SecretBox<Vec<u8>>,
    SecretBox<Vec<u8>>,
    SecretBox<Vec<u8>>,
)> {
    let user_id = Uuid::new_v4();
    let vault_id = Uuid::new_v4();
    let secret_id = Uuid::new_v4();

    // Generate account key
    let account_key = generate_account_key().context("Failed to generate account key")?;

    // Wrap account key with password (v3 envelope)
    let password_envelope = wrap_account_key(
        crypto,
        user_id,
        &SecretString::new(password.to_string().into()),
        &account_key,
    )
    .await
    .context("Failed to wrap account key")?;

    // Seal account key with recovery phrase
    let recovery_envelope = seal_with_recovery_phrase(
        crypto,
        user_id,
        &SecretString::new(recovery_phrase.to_string().into()),
        &account_key,
    )
    .await
    .context("Failed to seal with recovery phrase")?;

    // Generate vault key and encrypt with account key
    let vault_key = generate_account_key().context("Failed to generate vault key")?;
    let vault_key_envelope = seal_blob(
        crypto,
        &account_key,
        &vault_key,
        &AadContext::vault_key_envelope(vault_id, user_id),
    )
    .await
    .context("Failed to encrypt vault key")?;

    // Generate secret and encrypt with vault key
    let secret_plaintext = SecretBox::new(Box::new(b"my_super_secret_data_123!".to_vec()));
    let secret_blob = seal_blob(
        crypto,
        &vault_key,
        &secret_plaintext,
        &secret_context(secret_id, vault_id),
    )
    .await
    .context("Failed to encrypt secret")?;

    Ok((
        user_id,
        vault_id,
        secret_id,
        account_key,
        password_envelope,
        recovery_envelope,
        vault_key_envelope,
        secret_blob,
    ))
}

// ============================================================================
// Catégorie 5 : Tests de la chaîne de déchiffrement complète
// ============================================================================

#[tokio::test]
async fn test_full_decryption_chain_with_password() -> anyhow::Result<()> {
    let crypto = CryptoServiceImpl::with_defaults();
    let password = "MyStr0ng!Passw0rd";
    let recovery_phrase = "abandon ability able about above absent absorb abstract absurd abuse access accident account";

    let (
        user_id,
        vault_id,
        secret_id,
        _account_key_original,
        password_envelope,
        _recovery_envelope,
        vault_key_envelope,
        secret_blob,
    ) = setup_complete_environment(&crypto, password, recovery_phrase).await?;

    // Étape 1: Déverrouiller l'account key avec le mot de passe
    // (simulation: on a le password_envelope en DB)
    let encoded_password_envelope = encode_password_envelope(&password_envelope);
    let decoded_password_envelope = decode_password_envelope(&encoded_password_envelope)
        .context("Failed to decode password envelope")?;

    let account_key_result = unlock_password_envelope(
        &crypto,
        user_id,
        &decoded_password_envelope,
        &SecretString::new(password.to_string().into()),
    )
    .await
    .context("Failed to unlock password envelope")?;

    let account_key = account_key_result.context("Password should unlock the account key")?;

    // Étape 2: Déchiffrer la vault key avec l'account key
    let vault_context = AadContext::vault_key_envelope(vault_id, user_id);
    let vault_key_result = open_blob(
        &crypto,
        &account_key,
        vault_key_envelope.expose_secret(),
        &vault_context,
    )
    .await;

    assert!(vault_key_result.is_ok(), "Step 2 failed: decrypt vault key");
    let vault_key = vault_key_result.context("vault key decrypted in step 2")?;

    // Étape 3: Déchiffrer le secret avec la vault key
    let secret_context = secret_context(secret_id, vault_id);
    let secret_result = open_blob(
        &crypto,
        &vault_key,
        secret_blob.expose_secret(),
        &secret_context,
    )
    .await;

    assert!(secret_result.is_ok(), "Step 3 failed: decrypt secret");
    let decrypted_secret = secret_result.context("secret decrypted in step 3")?;

    // Vérifier que le secret déchiffré correspond au plaintext original
    assert_eq!(
        decrypted_secret.expose_secret(),
        b"my_super_secret_data_123!",
        "Decrypted secret does not match original plaintext"
    );
    Ok(())
}

#[tokio::test]
async fn test_full_decryption_chain_requires_all_components() -> anyhow::Result<()> {
    let crypto = CryptoServiceImpl::with_defaults();
    let password = "MyStr0ng!Passw0rd";
    let recovery_phrase = "abandon ability able about above absent absorb abstract absurd abuse access accident account";

    let (
        user_id,
        vault_id,
        secret_id,
        _account_key_original,
        password_envelope,
        _recovery_envelope,
        vault_key_envelope,
        secret_blob,
    ) = setup_complete_environment(&crypto, password, recovery_phrase).await?;

    // Récupérer toutes les enveloppes
    let encoded_password_envelope = encode_password_envelope(&password_envelope);
    let decoded_password_envelope = decode_password_envelope(&encoded_password_envelope)
        .context("Failed to decode password envelope")?;

    let vault_context = AadContext::vault_key_envelope(vault_id, user_id);
    let secret_context = secret_context(secret_id, vault_id);

    // Maintenant, tester que l'omission de n'importe quelle étape échoue

    // Test 1: Sans le bon mot de passe
    let wrong_password_result = unlock_password_envelope(
        &crypto,
        user_id,
        &decoded_password_envelope,
        &SecretString::new("wrong_password".to_string().into()),
    )
    .await
    .context("Should not panic")?;

    assert!(
        wrong_password_result.is_none(),
        "Should not unlock with wrong password"
    );

    // Test 2: Avec le bon mot de passe mais en essayant de déchiffrer la vault key avec la mauvaise clé
    let account_key = unlock_password_envelope(
        &crypto,
        user_id,
        &decoded_password_envelope,
        &SecretString::new(password.to_string().into()),
    )
    .await
    .context("Failed to unlock")?
    .context("Password should work")?;

    let wrong_vault_key = SecretBox::new(Box::new(vec![0u8; 32]));
    let result = open_blob(
        &crypto,
        &wrong_vault_key,
        vault_key_envelope.expose_secret(),
        &vault_context,
    )
    .await;
    assert!(result.is_err(), "Should fail with wrong vault key");

    // Test 3: Avec la bonne vault key mais en essayant de déchiffrer le secret avec la mauvaise clé
    let vault_key = open_blob(
        &crypto,
        &account_key,
        vault_key_envelope.expose_secret(),
        &vault_context,
    )
    .await
    .context("Should decrypt vault key")?;
    let wrong_secret_key = SecretBox::new(Box::new(vec![0u8; 32]));
    let result = open_blob(
        &crypto,
        &wrong_secret_key,
        secret_blob.expose_secret(),
        &secret_context,
    )
    .await;
    assert!(result.is_err(), "Should fail with wrong secret key");

    // Test 4: Vérifier que la bonne combinaison fonctionne
    let correct_result = open_blob(
        &crypto,
        &vault_key,
        secret_blob.expose_secret(),
        &secret_context,
    )
    .await;
    assert!(correct_result.is_ok(), "Should succeed with correct key");
    Ok(())
}

#[tokio::test]
async fn test_recovery_phrase_alternative_path() -> anyhow::Result<()> {
    // Tester que la recovery phrase permet aussi de déchiffrer l'account key
    let crypto = CryptoServiceImpl::with_defaults();
    let password = "MyStr0ng!Passw0rd";
    let recovery_phrase = "abandon ability able about above absent absorb abstract absurd abuse access accident account";

    let (
        user_id,
        vault_id,
        secret_id,
        account_key_original,
        _password_envelope,
        recovery_envelope,
        vault_key_envelope,
        secret_blob,
    ) = setup_complete_environment(&crypto, password, recovery_phrase).await?;

    // Déverrouiller l'account key avec la recovery phrase
    let account_key_result = open_with_recovery_phrase(
        &crypto,
        user_id,
        &SecretString::new(recovery_phrase.to_string().into()),
        &recovery_envelope,
    )
    .await
    .context("Should unlock with recovery phrase")?;

    assert_eq!(
        account_key_result.expose_secret(),
        account_key_original.expose_secret(),
        "Account key from recovery should match original"
    );

    // Maintenant, on peut déchiffrer la vault key
    let vault_context = AadContext::vault_key_envelope(vault_id, user_id);
    let vault_key_result = open_blob(
        &crypto,
        &account_key_result,
        vault_key_envelope.expose_secret(),
        &vault_context,
    )
    .await;

    assert!(
        vault_key_result.is_ok(),
        "Should decrypt vault key with account key from recovery"
    );

    // Et enfin le secret
    let secret_context = secret_context(secret_id, vault_id);
    let vault_key = vault_key_result.context("vault key decrypted from recovery path")?;
    let secret_result = open_blob(
        &crypto,
        &vault_key,
        secret_blob.expose_secret(),
        &secret_context,
    )
    .await;

    assert!(
        secret_result.is_ok(),
        "Should decrypt secret with vault key from recovery"
    );

    // Vérifier que le secret est correct
    assert_eq!(
        secret_result
            .context("secret decrypted from recovery path")?
            .expose_secret(),
        b"my_super_secret_data_123!",
        "Secret decrypted via recovery path should match original"
    );
    Ok(())
}

#[tokio::test]
async fn test_wrong_recovery_phrase_fails() -> anyhow::Result<()> {
    let crypto = CryptoServiceImpl::with_defaults();
    let password = "MyStr0ng!Passw0rd";
    let recovery_phrase = "abandon ability able about above absent absorb abstract absurd abuse access accident account";
    let wrong_phrase = "zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo wrong";

    let (user_id, _, _, _account_key_original, _password_envelope, recovery_envelope, _, _) =
        setup_complete_environment(&crypto, password, recovery_phrase).await?;

    // Try to open with wrong phrase
    let result = open_with_recovery_phrase(
        &crypto,
        user_id,
        &SecretString::new(wrong_phrase.to_string().into()),
        &recovery_envelope,
    )
    .await;

    assert!(
        result.is_err(),
        "Should fail to open with wrong recovery phrase"
    );
    Ok(())
}

#[tokio::test]
async fn test_account_key_consistency_across_paths() -> anyhow::Result<()> {
    // Vérifier que l'account key obtenue via le mot de passe est la même que celle via la recovery phrase
    let user_id = Uuid::new_v4();
    let crypto = CryptoServiceImpl::with_defaults();
    let password = "MyStr0ng!Passw0rd";
    let recovery_phrase = "abandon ability able about above absent absorb abstract absurd abuse access accident account";

    let account_key_original = generate_account_key().context("Failed to generate account key")?;

    // Wrap with password
    let password_envelope = wrap_account_key(
        &crypto,
        user_id,
        &SecretString::new(password.to_string().into()),
        &account_key_original,
    )
    .await
    .context("Failed to wrap")?;

    // Seal with recovery phrase
    let recovery_envelope = seal_with_recovery_phrase(
        &crypto,
        user_id,
        &SecretString::new(recovery_phrase.to_string().into()),
        &account_key_original,
    )
    .await
    .context("Failed to seal")?;

    // Unlock via password
    let encoded_password_envelope = encode_password_envelope(&password_envelope);
    let decoded_password_envelope =
        decode_password_envelope(&encoded_password_envelope).context("Failed to decode")?;
    let account_key_from_password = unlock_password_envelope(
        &crypto,
        user_id,
        &decoded_password_envelope,
        &SecretString::new(password.to_string().into()),
    )
    .await
    .context("Failed to unlock")?
    .context("Should unlock")?;

    // Unlock via recovery phrase
    let account_key_from_recovery = open_with_recovery_phrase(
        &crypto,
        user_id,
        &SecretString::new(recovery_phrase.to_string().into()),
        &recovery_envelope,
    )
    .await
    .context("Failed to open")?;

    // Les deux doivent donner la même account key
    assert_eq!(
        account_key_from_password.expose_secret(),
        account_key_from_recovery.expose_secret(),
        "Account key from password and recovery should be identical"
    );

    assert_eq!(
        account_key_from_password.expose_secret(),
        account_key_original.expose_secret(),
        "Account keys should match original"
    );
    Ok(())
}

#[tokio::test]
async fn test_envelope_version_validation_in_chain() -> anyhow::Result<()> {
    // Vérifier que les enveloppes avec des versions invalides sont rejetées
    let user_id = Uuid::new_v4();
    let crypto = CryptoServiceImpl::with_defaults();

    // Créer une enveloppe valide
    let account_key = generate_account_key().context("Failed to generate account key")?;
    let password = "test_password";
    let password_envelope = wrap_account_key(
        &crypto,
        user_id,
        &SecretString::new(password.to_string().into()),
        &account_key,
    )
    .await
    .context("Failed to wrap")?;

    let encoded = encode_password_envelope(&password_envelope);

    // Corrompre la version
    let mut corrupted = encoded.expose_secret().clone();
    corrupted[0] = 0; // Version invalide
    let corrupted_envelope = SecretBox::new(Box::new(corrupted));

    let result = decode_password_envelope(&corrupted_envelope);
    assert!(result.is_err(), "Should reject invalid version");

    // Corrompre avec une version future
    let mut future_version = encoded.expose_secret().clone();
    future_version[0] = 255; // Version future
    let future_envelope = SecretBox::new(Box::new(future_version));

    let result = decode_password_envelope(&future_envelope);
    assert!(result.is_err(), "Should reject future version");
    Ok(())
}

#[tokio::test]
async fn test_truncated_envelope_fails_in_chain() -> anyhow::Result<()> {
    let user_id = Uuid::new_v4();
    let crypto = CryptoServiceImpl::with_defaults();
    let password = "test_password";

    let account_key = generate_account_key().context("Failed to generate account key")?;
    let password_envelope = wrap_account_key(
        &crypto,
        user_id,
        &SecretString::new(password.to_string().into()),
        &account_key,
    )
    .await
    .context("Failed to wrap")?;

    let encoded = encode_password_envelope(&password_envelope);

    // Tronquer l'enveloppe
    let mut truncated = encoded.expose_secret().clone();
    truncated.truncate(10); // Trop court
    let truncated_envelope = SecretBox::new(Box::new(truncated));

    let result = decode_password_envelope(&truncated_envelope);
    assert!(result.is_err(), "Should reject truncated envelope");
    Ok(())
}

#[tokio::test]
async fn test_chain_with_legacy_password_envelope() -> anyhow::Result<()> {
    // Tester que la chaîne fonctionne aussi avec l'ancien format (v1)
    use heelonvault_core::services::auth_service::{
        PasswordEnvelope::Legacy, encode_password_envelope,
    };
    use heelonvault_core::services::crypto_service::CryptoServiceImpl;

    let user_id = Uuid::new_v4();
    let crypto = CryptoServiceImpl::with_defaults();
    let password = "test_password";

    // Créer un legacy envelope (v1) - la clé dérivée est utilisée directement comme master key
    let salt = crypto
        .generate_kdf_salt()
        .await
        .context("Failed to generate salt")?;
    let master_key = crypto
        .derive_key(&SecretString::new(password.to_string().into()), &salt)
        .await
        .context("Failed to derive key")?;

    // SecretBox<Vec<u8>> is not Clone: rebuild an independent copy for the envelope so
    // `master_key` stays available for the later comparison below.
    let master_key_copy = SecretBox::new(Box::new(master_key.expose_secret().clone()));
    let legacy_envelope = Legacy {
        salt,
        master_key: master_key_copy,
    };
    let encoded = encode_password_envelope(&legacy_envelope);

    // Décoder
    let decoded = decode_password_envelope(&encoded).context("Failed to decode")?;
    assert!(
        matches!(decoded, Legacy { .. }),
        "Should be legacy envelope"
    );

    // Déverrouiller avec le bon mot de passe
    let result = unlock_password_envelope(
        &crypto,
        user_id,
        &decoded,
        &SecretString::new(password.to_string().into()),
    )
    .await
    .context("Failed to unlock")?;

    assert!(result.is_some(), "Should unlock with correct password");
    let unlocked_key = result.context("legacy envelope unlocked with the correct password")?;

    // La clé doit correspondre à la clé dérivée
    assert_eq!(unlocked_key.expose_secret(), master_key.expose_secret());

    // Faire échouer avec le mauvais mot de passe
    let wrong_result = unlock_password_envelope(
        &crypto,
        user_id,
        &decoded,
        &SecretString::new("wrong_password".to_string().into()),
    )
    .await
    .context("Should not panic")?;

    assert!(
        wrong_result.is_none(),
        "Should not unlock with wrong password"
    );
    Ok(())
}
