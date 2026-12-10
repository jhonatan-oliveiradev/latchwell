use std::{
    fs::{self, File, OpenOptions, TryLockError},
    io::{self, Read, Write},
    path::{Path, PathBuf},
};

use tempfile::NamedTempFile;

use crate::{open, seal, OpenedVault, VaultError, MAX_ENVELOPE};

const PRIMARY: &str = "vault.lw";
const PREVIOUS: &str = "vault.previous.lw";
const LOCK: &str = "vault.lock";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StoreError {
    AlreadyExists,
    Busy,
    UnsafePath,
    DurabilityUncertain,
    Io(io::ErrorKind),
    Vault(VaultError),
}

impl From<io::Error> for StoreError {
    fn from(error: io::Error) -> Self {
        Self::Io(error.kind())
    }
}

impl From<VaultError> for StoreError {
    fn from(error: VaultError) -> Self {
        Self::Vault(error)
    }
}

/// Local snapshots in a trusted app-owned directory. No path is accepted from IPC.
pub struct VaultStore {
    directory: PathBuf,
}

impl VaultStore {
    pub fn in_directory(directory: impl AsRef<Path>) -> Result<Self, StoreError> {
        let directory = directory.as_ref();
        if !fs::symlink_metadata(directory)?.is_dir() {
            return Err(StoreError::UnsafePath);
        }
        Ok(Self {
            directory: fs::canonicalize(directory)?,
        })
    }

    /// Refuses to overwrite the current file or initialize over an existing backup.
    pub fn create(&self, passphrase: &str, plaintext: &[u8]) -> Result<(), StoreError> {
        let _guard = self.lock()?;
        let primary = self.directory.join(PRIMARY);
        if regular_file_exists(&primary)? || regular_file_exists(&self.directory.join(PREVIOUS))? {
            return Err(StoreError::AlreadyExists);
        }

        let staged = self.stage(&seal(passphrase, plaintext)?)?;
        let committed = staged.persist_noclobber(&primary).map_err(|e| {
            if e.error.kind() == io::ErrorKind::AlreadyExists {
                StoreError::AlreadyExists
            } else {
                e.error.into()
            }
        })?;
        self.confirm_write(&committed)
    }

    /// Only an authenticated current generation may be replaced. The backup is
    /// refreshed before the final rename, while the current file remains intact.
    pub fn replace(&self, passphrase: &str, plaintext: &[u8]) -> Result<(), StoreError> {
        let _guard = self.lock()?;
        let primary = self.directory.join(PRIMARY);
        let backup = self.directory.join(PREVIOUS);
        regular_file_exists(&backup)?;
        let old = read_bounded(&primary)?;
        drop(open(passphrase, &old)?);

        let next = self.stage(&seal(passphrase, plaintext)?)?;
        self.publish(self.stage(&old)?, &backup)?;
        self.publish(next, &primary)
    }

    pub fn open(&self, passphrase: &str) -> Result<OpenedVault, StoreError> {
        self.open_named(PRIMARY, passphrase)
    }

    /// Explicit, read-only recovery. Never promotes or overwrites automatically.
    pub fn open_previous(&self, passphrase: &str) -> Result<OpenedVault, StoreError> {
        self.open_named(PREVIOUS, passphrase)
    }

    fn open_named(&self, file: &str, passphrase: &str) -> Result<OpenedVault, StoreError> {
        let _guard = self.lock()?;
        Ok(open(
            passphrase,
            &read_bounded(&self.directory.join(file))?,
        )?)
    }

    fn lock(&self) -> Result<File, StoreError> {
        let path = self.directory.join(LOCK);
        regular_file_exists(&path)?;
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(path)?;
        if !file.metadata()?.is_file() {
            return Err(StoreError::UnsafePath);
        }
        file.try_lock().map_err(|error| match error {
            TryLockError::WouldBlock => StoreError::Busy,
            TryLockError::Error(error) => error.into(),
        })?;
        Ok(file)
    }

    fn stage(&self, envelope: &[u8]) -> Result<NamedTempFile, StoreError> {
        let mut staged = NamedTempFile::new_in(&self.directory)?;
        staged.write_all(envelope)?;
        staged.as_file().sync_all()?;
        Ok(staged)
    }

    fn publish(&self, staged: NamedTempFile, path: &Path) -> Result<(), StoreError> {
        let committed = staged.persist(path).map_err(|e| e.error)?;
        self.confirm_write(&committed)
    }

    fn confirm_write(&self, file: &File) -> Result<(), StoreError> {
        let uncertain = |_| StoreError::DurabilityUncertain;
        file.sync_all().map_err(uncertain)?;
        // Don't promise Windows directory durability across sudden power loss.
        #[cfg(unix)]
        File::open(&self.directory)
            .and_then(|directory| directory.sync_all())
            .map_err(uncertain)?;
        Ok(())
    }
}

fn regular_file_exists(path: &Path) -> Result<bool, StoreError> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_file() => Ok(true),
        Ok(_) => Err(StoreError::UnsafePath),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error.into()),
    }
}

fn read_bounded(path: &Path) -> Result<Vec<u8>, StoreError> {
    if !regular_file_exists(path)? {
        return Err(StoreError::Io(io::ErrorKind::NotFound));
    }
    let file = File::open(path)?;
    let metadata = file.metadata()?;
    if !metadata.is_file() {
        return Err(StoreError::UnsafePath);
    }
    if metadata.len() > MAX_ENVELOPE as u64 {
        return Err(VaultError::InvalidEnvelope.into());
    }
    let mut envelope = Vec::new();
    file.take(MAX_ENVELOPE as u64 + 1)
        .read_to_end(&mut envelope)?;
    if envelope.len() > MAX_ENVELOPE {
        return Err(VaultError::InvalidEnvelope.into());
    }
    Ok(envelope)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PHRASE: &str = "synthetic passphrase for interruption";

    #[test]
    fn interruption_before_publish_leaves_the_current_file_readable() {
        let dir = tempfile::tempdir().unwrap();
        let store = VaultStore::in_directory(dir.path()).unwrap();
        store.create(PHRASE, b"old fixture").unwrap();
        {
            let _guard = store.lock().unwrap();
            let old = fs::read(dir.path().join(PRIMARY)).unwrap();
            let next = store.stage(&seal(PHRASE, b"new fixture").unwrap()).unwrap();
            store
                .publish(store.stage(&old).unwrap(), &dir.path().join(PREVIOUS))
                .unwrap();
            drop(next);
        }
        assert_eq!(store.open(PHRASE).unwrap().as_bytes(), b"old fixture");
        assert_eq!(
            store.open_previous(PHRASE).unwrap().as_bytes(),
            b"old fixture"
        );
    }

    #[test]
    fn another_instance_cannot_write_while_the_lock_is_held() {
        let dir = tempfile::tempdir().unwrap();
        let first = VaultStore::in_directory(dir.path()).unwrap();
        let second = VaultStore::in_directory(dir.path()).unwrap();
        let _guard = first.lock().unwrap();
        assert_eq!(
            second.create(PHRASE, b"fixture").err(),
            Some(StoreError::Busy)
        );
        assert!(!dir.path().join(PRIMARY).exists());
    }
}
