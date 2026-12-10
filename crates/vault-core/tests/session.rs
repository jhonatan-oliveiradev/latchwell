use latchwell_vault_core::store::{StoreError, VaultStore};
use latchwell_vault_core::{SessionError, VaultError, VaultGeneration, VaultSession};

const MASTER: &str = "fictional master test phrase";
const WRONG: &str = "fictional but incorrect phrase";

#[test]
fn local_session_is_locked_until_authenticated_and_can_be_locked_again() {
    let dir = tempfile::tempdir().unwrap();
    let store = VaultStore::in_directory(dir.path()).unwrap();
    store.create(MASTER, b"fictional current").unwrap();

    let mut session = VaultSession::new(store);
    assert_eq!(session.with_payload(|_| ()), Err(SessionError::Locked));
    session.unlock(MASTER, VaultGeneration::Current).unwrap();
    assert_eq!(
        session.with_payload(|bytes| bytes == b"fictional current"),
        Ok(true)
    );
    session.lock();
    assert_eq!(session.with_payload(|_| ()), Err(SessionError::Locked));
}

#[test]
fn failed_reauthentication_never_leaves_an_old_session_open() {
    let dir = tempfile::tempdir().unwrap();
    let store = VaultStore::in_directory(dir.path()).unwrap();
    store.create(MASTER, b"fictional current").unwrap();
    let mut session = VaultSession::new(store);
    session.unlock(MASTER, VaultGeneration::Current).unwrap();
    assert_eq!(
        session.unlock(WRONG, VaultGeneration::Current),
        Err(SessionError::Store(StoreError::Vault(
            VaultError::Authentication
        )))
    );
    assert_eq!(session.with_payload(|_| ()), Err(SessionError::Locked));
}

#[test]
fn previous_generation_requires_an_explicit_choice_and_is_not_promoted() {
    let dir = tempfile::tempdir().unwrap();
    let store = VaultStore::in_directory(dir.path()).unwrap();
    store.create(MASTER, b"fictional previous").unwrap();
    store.replace(MASTER, b"fictional current").unwrap();
    let mut session = VaultSession::new(store);
    session.unlock(MASTER, VaultGeneration::Previous).unwrap();
    assert_eq!(
        session.with_payload(|bytes| bytes == b"fictional previous"),
        Ok(true)
    );
    session.lock();
    session.unlock(MASTER, VaultGeneration::Current).unwrap();
    assert_eq!(
        session.with_payload(|bytes| bytes == b"fictional current"),
        Ok(true)
    );
}

#[test]
fn damaged_current_generation_never_unlocks_the_previous_one_implicitly() {
    let dir = tempfile::tempdir().unwrap();
    let store = VaultStore::in_directory(dir.path()).unwrap();
    store.create(MASTER, b"fictional previous").unwrap();
    store.replace(MASTER, b"fictional current").unwrap();
    std::fs::write(dir.path().join("vault.lw"), b"corrupt fixture").unwrap();

    let mut session = VaultSession::new(store);
    assert_eq!(
        session.unlock(MASTER, VaultGeneration::Current),
        Err(SessionError::Store(StoreError::Vault(
            VaultError::InvalidEnvelope
        )))
    );
    assert_eq!(session.with_payload(|_| ()), Err(SessionError::Locked));
    session.unlock(MASTER, VaultGeneration::Previous).unwrap();
    assert_eq!(
        session.with_payload(|bytes| bytes == b"fictional previous"),
        Ok(true)
    );
}
