use std::time::{Duration, Instant};

use crate::store::{StoreError, VaultStore};
use crate::OpenedVault;

const SESSION_LIMIT: Duration = Duration::from_secs(5 * 60);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VaultGeneration {
    Current,
    Previous,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionError {
    Locked,
    Store(StoreError),
}

/// Read-only native session for a trusted, single state owner. Not an IPC API.
/// No passphrase is retained. The opened payload is dropped on lock or expiry.
pub struct VaultSession {
    store: VaultStore,
    opened: Option<(OpenedVault, Instant)>,
}

impl VaultSession {
    pub fn new(store: VaultStore) -> Self {
        Self {
            store,
            opened: None,
        }
    }

    /// An unlock attempt, including a failed one, discards any old session.
    /// Selecting Current never falls back to Previous.
    pub fn unlock(
        &mut self,
        passphrase: &str,
        generation: VaultGeneration,
    ) -> Result<(), SessionError> {
        self.lock();
        let opened = match generation {
            VaultGeneration::Current => self.store.open(passphrase),
            VaultGeneration::Previous => self.store.open_previous(passphrase),
        }
        .map_err(SessionError::Store)?;
        self.opened = Some((opened, Instant::now() + SESSION_LIMIT));
        Ok(())
    }

    pub fn lock(&mut self) {
        self.opened = None;
    }

    /// The native owner must also call this on a timer when idle, and lock
    /// explicitly on suspend and OS session lock. There is no background thread.
    pub fn expire_if_due(&mut self) {
        if self
            .opened
            .as_ref()
            .is_some_and(|(_, deadline)| Instant::now() >= *deadline)
        {
            self.lock();
        }
    }

    /// A borrow cannot escape in the callback's return value. Trusted callers
    /// still must not copy, log or serialize these bytes.
    pub fn with_payload<R>(&mut self, read: impl FnOnce(&[u8]) -> R) -> Result<R, SessionError> {
        self.expire_if_due();
        let (opened, _) = self.opened.as_ref().ok_or(SessionError::Locked)?;
        Ok(read(opened.as_bytes()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expired_payload_is_dropped_before_any_read() {
        const MASTER: &str = "fictional session expiry phrase";
        let dir = tempfile::tempdir().unwrap();
        let store = VaultStore::in_directory(dir.path()).unwrap();
        store.create(MASTER, b"fictional payload").unwrap();
        let mut session = VaultSession::new(store);
        session.unlock(MASTER, VaultGeneration::Current).unwrap();
        session.opened.as_mut().unwrap().1 = Instant::now();
        assert_eq!(
            session.with_payload(|_| panic!("expired callback was invoked")),
            Err::<(), _>(SessionError::Locked)
        );
        assert!(session.opened.is_none());
    }
}
