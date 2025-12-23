use sha3::{Digest, Keccak256};
use k256::ecdsa::{SigningKey, VerifyingKey};
use rand::rngs::OsRng;

pub type Hash = [u8; 32];
pub type Address = [u8; 20];

pub fn keccak256(data: &[u8]) -> Hash {
    let mut hasher = Keccak256::new();
    hasher.update(data);
    hasher.finalize().into()
}

pub fn generate_keypair() -> (SigningKey, VerifyingKey) {
    let signing_key = SigningKey::random(&mut OsRng);
    let verifying_key = VerifyingKey::from(&signing_key);
    (signing_key, verifying_key)
}
