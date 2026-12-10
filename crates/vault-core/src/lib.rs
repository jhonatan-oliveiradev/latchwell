#![forbid(unsafe_code)]

//! Versioned authenticated encryption for the local-vault experiment.
//! This crate is intentionally not linked into the desktop app or an IPC surface.

use argon2::{Algorithm, Argon2, Block, Params, Version};
use chacha20poly1305::{AeadInOut, KeyInit, Tag, XChaCha20Poly1305, XNonce};
use zeroize::Zeroizing;

const PREFIX: &[u8; 8] = b"LATCHWL\x01";
const SALT_LEN: usize = 16;
const NONCE_LEN: usize = 24;
const TAG_LEN: usize = 16;
const KEY_LEN: usize = 32;
const NONCE_AT: usize = PREFIX.len() + SALT_LEN;
const HEADER_LEN: usize = NONCE_AT + NONCE_LEN;
pub const MAX_PAYLOAD: usize = 1024 * 1024;
const MAX_ENVELOPE: usize = HEADER_LEN + MAX_PAYLOAD + TAG_LEN;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VaultError {
    InvalidPassphrase,
    PayloadTooLarge,
    InvalidEnvelope,
    Authentication,
    Crypto,
}

impl std::fmt::Display for VaultError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::InvalidPassphrase => "Passphrase is outside the supported limits.",
            Self::PayloadTooLarge => "Vault payload exceeds the supported limit.",
            Self::InvalidEnvelope => "Vault envelope is malformed or unsupported.",
            Self::Authentication => "Could not unlock the vault with this passphrase.",
            Self::Crypto => "Vault cryptographic operation failed.",
        })
    }
}

impl std::error::Error for VaultError {}

/// Decrypted payload. No debug formatting or serialization, and the owned buffer
/// is zeroized on drop. Callers remain responsible for any copies they create.
pub struct OpenedVault(Zeroizing<Vec<u8>>);

impl OpenedVault {
    pub fn as_bytes(&self) -> &[u8] {
        self.0.as_slice()
    }
}

fn validate_passphrase(passphrase: &str) -> Result<(), VaultError> {
    if passphrase.len() > 1024
        || passphrase.trim().is_empty()
        || passphrase.chars().take(15).count() < 15
    {
        return Err(VaultError::InvalidPassphrase);
    }
    Ok(())
}

fn cipher(passphrase: &str, salt: &[u8]) -> Result<XChaCha20Poly1305, VaultError> {
    // The parameters are part of version 1, not attacker-controlled file input.
    let params = Params::new(65_536, 3, 4, Some(KEY_LEN)).map_err(|_| VaultError::Crypto)?;
    let mut memory = Zeroizing::new(vec![Block::default(); params.block_count()]);
    let mut key = Zeroizing::new([0_u8; KEY_LEN]);
    Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
        .hash_password_into_with_memory(passphrase.as_bytes(), salt, &mut key[..], &mut memory[..])
        .map_err(|_| VaultError::Crypto)?;
    XChaCha20Poly1305::new_from_slice(&key[..]).map_err(|_| VaultError::Crypto)
}

/// Encrypts a test payload, generating a fresh OS-random salt and nonce.
pub fn seal(passphrase: &str, payload: &[u8]) -> Result<Vec<u8>, VaultError> {
    validate_passphrase(passphrase)?;
    if payload.len() > MAX_PAYLOAD {
        return Err(VaultError::PayloadTooLarge);
    }

    let mut header = [0_u8; HEADER_LEN];
    header[..PREFIX.len()].copy_from_slice(PREFIX);
    getrandom::fill(&mut header[PREFIX.len()..]).map_err(|_| VaultError::Crypto)?;
    let (salt, nonce) = header[PREFIX.len()..].split_at(SALT_LEN);
    let nonce = XNonce::try_from(nonce).map_err(|_| VaultError::Crypto)?;
    let mut body = Zeroizing::new(payload.to_vec());
    let tag = cipher(passphrase, salt)?
        .encrypt_inout_detached(&nonce, &header, body.as_mut_slice().into())
        .map_err(|_| VaultError::Crypto)?;

    let mut envelope = Vec::with_capacity(HEADER_LEN + body.len() + TAG_LEN);
    envelope.extend_from_slice(&header);
    envelope.extend_from_slice(&body);
    envelope.extend_from_slice(&tag);
    Ok(envelope)
}

/// Authenticates the entire payload before exposing it to the caller.
pub fn open(passphrase: &str, envelope: &[u8]) -> Result<OpenedVault, VaultError> {
    if !(HEADER_LEN + TAG_LEN..=MAX_ENVELOPE).contains(&envelope.len())
        || !envelope.starts_with(PREFIX)
    {
        return Err(VaultError::InvalidEnvelope);
    }

    validate_passphrase(passphrase)?;
    let (header, body_and_tag) = envelope.split_at(HEADER_LEN);
    let (salt, nonce) = header[PREFIX.len()..].split_at(SALT_LEN);
    let (body, tag) = body_and_tag.split_at(body_and_tag.len() - TAG_LEN);
    let nonce = XNonce::try_from(nonce).map_err(|_| VaultError::InvalidEnvelope)?;
    let tag = Tag::try_from(tag).map_err(|_| VaultError::InvalidEnvelope)?;
    let mut decrypted = Zeroizing::new(body.to_vec());
    cipher(passphrase, salt)?
        .decrypt_inout_detached(&nonce, header, decrypted.as_mut_slice().into(), &tag)
        .map_err(|_| VaultError::Authentication)?;
    Ok(OpenedVault(decrypted))
}

pub mod store;

mod session;
pub use session::{SessionError, VaultGeneration, VaultSession};
