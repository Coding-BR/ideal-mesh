use super::generate_keypair;
use crate::noise::{CipherState, HandshakeRole, NoiseError, NoiseSession};

fn receiver() -> NoiseSession {
    let public = generate_keypair().public_key();
    NoiseSession::from_handshake(
        HandshakeRole::Responder,
        CipherState::new([1; 32]),
        CipherState::new([2; 32]),
        [0; 32],
        public,
    )
}

fn seal(counter: u64, aad: &[u8]) -> Vec<u8> {
    let mut cipher = CipherState::new([2; 32]);
    cipher.nonce = counter;
    cipher.encrypt_with_aad(b"synthetic payload", aad).unwrap()
}

fn exercise(with_aad: bool) {
    let aad: &[u8] = if with_aad { b"synthetic header" } else { b"" };
    let mut session = receiver();
    let open = |session: &mut NoiseSession, ciphertext: &[u8], counter: u64| {
        if with_aad {
            session.decrypt_with_replay_check_and_aad(ciphertext, counter, aad)
        } else {
            session.decrypt_with_replay_check(ciphertext, counter)
        }
    };
    let first = seal(0, aad);
    assert_eq!(open(&mut session, &first, 0).unwrap(), b"synthetic payload");
    let middle = seal(2048, aad);
    assert_eq!(
        open(&mut session, &middle, 2048).unwrap(),
        b"synthetic payload"
    );
    let high = (1u64 << 32) + 1;
    let valid = seal(high, aad);
    if with_aad {
        assert!(
            session
                .decrypt_with_replay_check_and_aad(&valid, high, b"wrong header")
                .is_err()
        );
        assert_eq!(session.highest_received_counter(), 2048);
    }
    let mut invalid = valid.clone();
    let last = invalid.last_mut().unwrap();
    *last ^= 1;
    assert!(open(&mut session, &invalid, high).is_err());
    assert_eq!(session.highest_received_counter(), 2048);
    assert_eq!(
        open(&mut session, &valid, high).unwrap(),
        b"synthetic payload"
    );
    assert!(matches!(
        open(&mut session, &first, 0),
        Err(NoiseError::ReplayDetected(0))
    ));
    assert_eq!(session.highest_received_counter(), high);
}

#[test]
fn authenticated_noise_rejects_old_replay() {
    exercise(false);
}

#[test]
fn authenticated_fmp_aad_rejects_old_replay() {
    exercise(true);
}
