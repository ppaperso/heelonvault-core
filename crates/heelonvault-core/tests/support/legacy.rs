//! Values as versions older than the record binding (`services::aad`) stored them. The library
//! no longer writes these layouts, so the fixtures build them directly with AES-GCM.
#![allow(dead_code)] // shared across test binaries, each one uses a different subset

use aes_gcm::aead::Aead;
use aes_gcm::aead::consts::U12;
use aes_gcm::{Aes256Gcm, KeyInit, Nonce};
use anyhow::Context as _;
use secrecy::{ExposeSecret, SecretBox};

/// `nonce || ciphertext`: vault keys, login TOTP secret, secret values and password history.
pub fn unbound_blob(key: &[u8], plaintext: &[u8]) -> anyhow::Result<SecretBox<Vec<u8>>> {
    let mut nonce = [0_u8; 12];
    getrandom::fill(&mut nonce).context("nonce")?;
    let nonce_ga: Nonce<U12> = nonce.into();
    let ciphertext = Aes256Gcm::new_from_slice(key)
        .context("key")?
        .encrypt(&nonce_ga, plaintext)
        .map_err(|_| anyhow::anyhow!("encrypt"))?;
    let mut blob = nonce.to_vec();
    blob.extend_from_slice(&ciphertext);
    Ok(SecretBox::new(Box::new(blob)))
}

/// `1 || nonce || ciphertext`: legacy recovery phrase and sealed metadata fields.
pub fn unbound_versioned(key: &[u8], plaintext: &[u8]) -> anyhow::Result<SecretBox<Vec<u8>>> {
    let mut blob = vec![1_u8];
    blob.extend_from_slice(unbound_blob(key, plaintext)?.expose_secret());
    Ok(SecretBox::new(Box::new(blob)))
}
