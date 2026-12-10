# Latchwell vault core experiment

Status: foundation only. This standalone Rust crate is not linked into the desktop preview.
There is no storage path, IPC command, browser connector, screen/clipboard access, or vault UI.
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

## Before storing user data

1. Implement access through a single trusted Rust state owner; keep KDF work off the UI thread
   and bound concurrent calls. Use an app-owned directory, atomic writes with prior-file
   recovery, and explicit migration/backup policy. Validate restore and simulate interrupted writes.
2. Define locking, safe input/reveal, and single-purpose local commands. Never hand out the
   complete decrypted vault to a WebView. Verify that pages, pop-ups and browser profiles
   cannot call these capabilities. Treat Windows Hello as separate opt-in local consent, not
   an assumption about Credential Manager.
3. Run the fault/lock/storage tests on clean Windows profiles, review dependencies and threat
   boundaries independently, and validate a signed build before real data. No automatic
   migration, synchronization, third-party access or recovery promises in this experiment.
