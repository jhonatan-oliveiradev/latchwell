use latchwell_vault_core::{open, seal, VaultError, MAX_PAYLOAD};

const PASSPHRASE: &str = "synthetic preview frase de teste";
const WRONG: &str = "another synthetic phrase only";
const FIXTURE: &[u8] =
    br#"[{"login":"fixture-user","secret":"fixture-value","origin":"https://example.test"}]"#;
const PREFIX: &[u8] = b"LATCHWL\x01";
const SALT_AT: usize = PREFIX.len();
const NONCE_AT: usize = SALT_AT + 16;
const BODY_AT: usize = NONCE_AT + 24;

#[test]
fn envelope_round_trips_and_never_contains_fixture_fields() {
    let first = seal(PASSPHRASE, FIXTURE).expect("seal test fixture");
    let second = seal(PASSPHRASE, FIXTURE).expect("seal same fixture again");
    assert_eq!(&first[..PREFIX.len()], PREFIX);
    assert_ne!(&first[SALT_AT..NONCE_AT], &second[SALT_AT..NONCE_AT]);
    assert_ne!(&first[NONCE_AT..BODY_AT], &second[NONCE_AT..BODY_AT]);
    assert_ne!(&first[BODY_AT..], &second[BODY_AT..]);
    for field in [
        b"fixture-user".as_slice(),
        b"fixture-value",
        b"example.test",
    ] {
        assert!(!first.windows(field.len()).any(|slice| slice == field));
    }
    assert_eq!(open(PASSPHRASE, &first).unwrap().as_bytes(), FIXTURE);
}

#[test]
fn wrong_passphrase_and_tampering_cannot_open_the_vault() {
    let sealed = seal(PASSPHRASE, FIXTURE).expect("seal test fixture");
    assert_eq!(open(WRONG, &sealed).err(), Some(VaultError::Authentication));
    for at in [SALT_AT, NONCE_AT, BODY_AT, sealed.len() - 1] {
        let mut changed = sealed.clone();
        changed[at] ^= 1;
        assert_eq!(
            open(PASSPHRASE, &changed).err(),
            Some(VaultError::Authentication)
        );
    }
}

#[test]
fn malformed_envelopes_and_unbounded_inputs_are_rejected() {
    assert_eq!(
        open(PASSPHRASE, b"").err(),
        Some(VaultError::InvalidEnvelope)
    );
    assert_eq!(
        seal("1234", FIXTURE).err(),
        Some(VaultError::InvalidPassphrase)
    );
    assert_eq!(
        seal(&"a".repeat(1025), FIXTURE).err(),
        Some(VaultError::InvalidPassphrase)
    );
    assert_eq!(
        seal(PASSPHRASE, &vec![0; MAX_PAYLOAD + 1]).err(),
        Some(VaultError::PayloadTooLarge)
    );
    assert_eq!(
        open(PASSPHRASE, &vec![0; BODY_AT + 16 + MAX_PAYLOAD + 1]).err(),
        Some(VaultError::InvalidEnvelope)
    );
    let minimum = seal(PASSPHRASE, b"").expect("seal empty payload");
    assert_eq!(minimum.len(), BODY_AT + 16);
    assert!(open(PASSPHRASE, &minimum).unwrap().as_bytes().is_empty());
    assert_eq!(
        open(PASSPHRASE, &minimum[..minimum.len() - 1]).err(),
        Some(VaultError::InvalidEnvelope)
    );
    let mut unsupported = minimum;
    unsupported[PREFIX.len() - 1] = 2;
    assert_eq!(
        open(PASSPHRASE, &unsupported).err(),
        Some(VaultError::InvalidEnvelope)
    );
}

#[test]
fn opens_independent_reference_vector() {
    // Generated offline with argon2-cffi 25.1.0 and PyNaCl 1.6.2.
    // Fixed salt and nonce are test-only; seal() always uses the OS RNG.
    let vector = [
        0x4c, 0x41, 0x54, 0x43, 0x48, 0x57, 0x4c, 0x01, 0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06,
        0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e, 0x0f, 0x20, 0x21, 0x22, 0x23, 0x24, 0x25,
        0x26, 0x27, 0x28, 0x29, 0x2a, 0x2b, 0x2c, 0x2d, 0x2e, 0x2f, 0x30, 0x31, 0x32, 0x33, 0x34,
        0x35, 0x36, 0x37, 0x3c, 0xf1, 0x6d, 0xa4, 0x2d, 0x3a, 0x96, 0xfb, 0x9c, 0x18, 0x48, 0xa1,
        0x93, 0xad, 0xd0, 0xd2, 0x74, 0x55, 0xa1, 0x90, 0x40, 0x67, 0x4b, 0x1b, 0xc9, 0x3f, 0xd2,
        0x94, 0xdd, 0x11, 0xd4, 0x9c, 0x58, 0xc1, 0x8d, 0xd9, 0x42, 0x8b, 0x44, 0x48, 0x72, 0xe9,
        0x5d, 0x12, 0x39, 0xdc, 0x03, 0x82,
    ];
    assert_eq!(
        open(PASSPHRASE, &vector).unwrap().as_bytes(),
        b"independent offline test payload"
    );
}
