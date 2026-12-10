# Latchwell vault core experiment

Status: foundation only. This standalone Rust crate is not linked into the desktop preview.
The crate has experimental on-disk snapshots; there is no app storage path, IPC command,
browser connector, screen/clipboard access, or vault UI.
Use fictional data only; the format is experimental and carries no migration promise.

## Version 1 bytes

| Field | Bytes | Meaning |
| --- | ---: | --- |
| Prefix | 8 | ASCII `LATCHWL` and version byte `01` |
| Salt | 16 | New random salt from the OS for every seal |
| Nonce | 24 | New random XChaCha20 nonce from the OS for every seal |
| Ciphertext | 0–1,048,576 | Authenticated encryption of the entire input, not separate records |
| Tag | 16 | Poly1305 tag |

Version 1 derives a 32-byte key with Argon2id v1.3, 64 MiB, three iterations, four lanes,
the fixed lower-memory recommendation from [RFC 9106 §§4 and 7.4](https://www.rfc-editor.org/rfc/rfc9106.html).
[RustCrypto’s XChaCha20-Poly1305](https://docs.rs/chacha20poly1305/0.11.0/chacha20poly1305/)
authenticates the complete header as associated data. Tags are checked before bytes are returned.
No parameters are read from the file other than the fixed header fields; size and version are
checked before key derivation. Wrong passphrase, corrupt ciphertext or a tampered salt/nonce/tag
all fail without exposing plaintext. The caller supplies an exact UTF-8 passphrase; there is
no normalization or trimming before key derivation. Fifteen characters is a minimum guard, not
a guarantee of strength. Recommend a long passphrase made of randomly selected words in the UI.

Key, Argon2 working blocks and owned plaintext buffers use best-effort zeroization. This is not
a defense against malware under the same account, page files or crash dumps, process inspection
while unlocked, replacement by an older valid vault, or deletion. Size and format are visible;
account fields are not in the header.

## Local snapshot experiment

The trusted Rust caller provides an app-owned directory on a local filesystem. Initialize
without replacing an existing vault or backup. Updates authenticate the current snapshot,
flush a temporary encrypted replacement, publish a copy of the previous encrypted snapshot,
then replace the primary by rename in the same directory. A file lock serializes cooperating
operations. Reads are bounded; normal unlock never silently falls back to the backup.
Recovery is an explicit read of the previous encrypted snapshot, not automatic promotion.
Tests cover reopen, incorrect passphrase, damaged primary, concurrent lock, and an
interruption simulated before the final rename. Unpublished temporary files contain only
ciphertext. The OS may leave such files behind after a crash.

Files are flushed; Unix also flushes the parent directory. On Windows this does not promise
metadata durability during abrupt power loss. A durability error after a rename means
callers must reopen to learn the current state. This is not protection against file rollback
by a local attacker, arbitrary caller paths, network filesystems, or loss of both copies.

## Native read-only session

A trusted Rust owner can unlock the current snapshot or explicitly open the previous one.
Any new unlock attempt discards the old session first, including on wrong passphrase.
The snapshot is read-only and no master passphrase is retained. A payload is accessible
only through a Rust callback while the session is open. Dropping or locking the session
discards its owned plaintext buffer with best-effort zeroization; trusted callers must
not copy, log or serialize the payload wholesale.

The session has a fixed five-minute deadline from successful unlock, not reset by reads.
It rejects a read at or after that deadline and removes the payload. This crate has no
background timer: the eventual native state owner must also tick expiry when idle and
lock on OS session lock, suspend, exit and other trust-boundary changes. No production
desktop behavior is implied.

## Native lifecycle smoke (developer only)

`cargo run --locked --release --manifest-path crates/vault-core/Cargo.toml --example native_lifecycle`
runs a separate Rust executable, never the packaged Tauri app. It creates a fresh
application-created directory under OS temp and seeds one encrypted fictional record.
There is no command or field to pass a real vault, passphrase, or payload to the example.

One native worker owns the session. The caller gets only a fixture verification result,
never record bytes. The smoke checks initially locked, successful unlock, explicit lock,
expiry while idle (with no incoming reads), shutdown from an open state, and directory
cleanup after the worker stops. Its short deadline is only for the smoke. No user data,
network, clipboard, screen access, browser integration, or WebView commands are involved.
Interruption can leave a temporary directory containing only public synthetic fixture
material; production desktop storage and OS lifecycle signals are still future work.

## Before storing user data

1. Implement access through a single trusted Rust state owner; keep KDF work off the UI thread
   and bound concurrent calls. Set the private app-owned storage directory and an explicit
   migration and recovery policy. Validate behavior under Windows filesystem faults.
2. Define locking, safe input/reveal, and single-purpose local commands. Never hand out the
   complete decrypted vault to a WebView. Verify that pages, pop-ups and browser profiles
   cannot call these capabilities. Treat Windows Hello as separate opt-in local consent, not
   an assumption about Credential Manager.
3. Run the fault/lock/storage tests on clean Windows profiles, review dependencies and threat
   boundaries independently, and validate a signed build before real data. No automatic
   migration, synchronization, third-party access or recovery promises in this experiment.
