// Substituto de teste por referências em memória. Não implementa criptografia.
mod noise {
    use std::{
        cell::RefCell,
        collections::{BTreeMap, BTreeSet},
    };

    #[derive(Clone, Debug)]
    pub struct PublicKey;
    pub enum HandshakeRole {
        Responder,
    }
    #[derive(Debug)]
    pub enum NoiseError {
        ReplayDetected(u64),
        Authentication,
    }

    struct Record {
        key: [u8; 32],
        counter: u64,
        aad: Vec<u8>,
        data: Vec<u8>,
    }
    thread_local! {
        static RECORDS: RefCell<BTreeMap<u64, Record>> = const { RefCell::new(BTreeMap::new()) };
    }

    pub struct CipherState {
        pub nonce: u64,
        key: [u8; 32],
    }
    impl CipherState {
        pub fn new(key: [u8; 32]) -> Self {
            Self { nonce: 0, key }
        }
        pub fn encrypt_with_aad(&mut self, data: &[u8], aad: &[u8]) -> Result<Vec<u8>, NoiseError> {
            let id = RECORDS.with(|records| {
                let mut records = records.borrow_mut();
                let id = records.len() as u64 + 1;
                records.insert(
                    id,
                    Record {
                        key: self.key,
                        counter: self.nonce,
                        aad: aad.to_vec(),
                        data: data.to_vec(),
                    },
                );
                id
            });
            self.nonce += 1;
            Ok(id.to_le_bytes().to_vec())
        }
    }
    pub struct NoiseSession {
        highest: u64,
        seen: BTreeSet<u64>,
        key: [u8; 32],
    }
    impl NoiseSession {
        pub fn from_handshake(
            _: HandshakeRole,
            _: CipherState,
            recv: CipherState,
            _: [u8; 32],
            _: PublicKey,
        ) -> Self {
            Self {
                highest: 0,
                seen: BTreeSet::new(),
                key: recv.key,
            }
        }
        pub fn highest_received_counter(&self) -> u64 {
            self.highest
        }
        pub fn decrypt_with_replay_check(
            &mut self,
            packet: &[u8],
            counter: u64,
        ) -> Result<Vec<u8>, NoiseError> {
            self.decrypt_with_replay_check_and_aad(packet, counter, &[])
        }
        pub fn decrypt_with_replay_check_and_aad(
            &mut self,
            packet: &[u8],
            counter: u64,
            aad: &[u8],
        ) -> Result<Vec<u8>, NoiseError> {
            if self.seen.contains(&counter) || self.highest.saturating_sub(counter) >= 2048 {
                return Err(NoiseError::ReplayDetected(counter));
            }
            let id = u64::from_le_bytes(packet.try_into().map_err(|_| NoiseError::Authentication)?);
            let data = RECORDS.with(|records| {
                let records = records.borrow();
                let record = records.get(&id).ok_or(NoiseError::Authentication)?;
                if record.key != self.key || record.counter != counter || record.aad != aad {
                    return Err(NoiseError::Authentication);
                }
                Ok(record.data.clone())
            })?;
            self.highest = self.highest.max(counter);
            self.seen.insert(counter);
            Ok(data)
        }
    }
}
mod fixture {
    struct Pair;
    impl Pair {
        fn public_key(&self) -> crate::noise::PublicKey {
            crate::noise::PublicKey
        }
    }
    fn generate_keypair() -> Pair {
        Pair
    }
    mod authenticated {
        include!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/experiments/p492/p492_authenticated_tests.rs"
        ));
    }
}
