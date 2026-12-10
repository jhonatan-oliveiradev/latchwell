use std::fs;

use latchwell_vault_core::{
    store::{StoreError, VaultStore},
    VaultError,
};

const PHRASE: &str = "synthetic passphrase for file tests";
const WRONG: &str = "wrong synthetic passphrase";
const FIRST: &[u8] = b"fixture-password-from-first-save";
const SECOND: &[u8] = b"fixture-password-from-second-save";

#[test]
fn stores_only_ciphertext_and_reopens_in_a_new_owner() {
    let dir = tempfile::tempdir().unwrap();
    let store = VaultStore::in_directory(dir.path()).unwrap();
    store.create(PHRASE, FIRST).unwrap();
    assert_eq!(
        store.create(PHRASE, SECOND).err(),
        Some(StoreError::AlreadyExists)
    );
    let raw = fs::read(dir.path().join("vault.lw")).unwrap();
    assert!(!raw.windows(FIRST.len()).any(|chunk| chunk == FIRST));
    let restarted = VaultStore::in_directory(dir.path()).unwrap();
    assert_eq!(restarted.open(PHRASE).unwrap().as_bytes(), FIRST);
}

#[test]
fn update_retains_the_authenticated_previous_generation() {
    let dir = tempfile::tempdir().unwrap();
    let store = VaultStore::in_directory(dir.path()).unwrap();
    store.create(PHRASE, FIRST).unwrap();
    assert_eq!(
        store.replace(WRONG, SECOND).err(),
        Some(StoreError::Vault(VaultError::Authentication))
    );
    assert_eq!(store.open(PHRASE).unwrap().as_bytes(), FIRST);
    store.replace(PHRASE, SECOND).unwrap();
    assert_eq!(store.open(PHRASE).unwrap().as_bytes(), SECOND);
    assert_eq!(store.open_previous(PHRASE).unwrap().as_bytes(), FIRST);
}

#[test]
fn corrupted_primary_does_not_hide_itself_or_replace_the_backup() {
    let dir = tempfile::tempdir().unwrap();
    let store = VaultStore::in_directory(dir.path()).unwrap();
    store.create(PHRASE, FIRST).unwrap();
    store.replace(PHRASE, SECOND).unwrap();
    let primary = dir.path().join("vault.lw");
    let backup = dir.path().join("vault.previous.lw");
    let previous = fs::read(&backup).unwrap();
    fs::write(&primary, b"interrupted fixture bytes").unwrap();
    assert_eq!(
        store.open(PHRASE).err(),
        Some(StoreError::Vault(VaultError::InvalidEnvelope))
    );
    assert_eq!(
        store.replace(PHRASE, SECOND).err(),
        Some(StoreError::Vault(VaultError::InvalidEnvelope))
    );
    assert_eq!(fs::read(&backup).unwrap(), previous);
    assert_eq!(store.open_previous(PHRASE).unwrap().as_bytes(), FIRST);
}
