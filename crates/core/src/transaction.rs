use serde::{Serialize, Deserialize};
use crate::crypto::{Address};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transaction {
    pub sender: Address,
    pub nonce: u64,
    pub calldata: Vec<u8>,
    pub signature: Vec<u8>,
    pub gas_limit: u64,
    // Future: access lists, paymaster (AA)
}

impl Transaction {
    pub fn new(sender: Address, nonce: u64, calldata: Vec<u8>, gas_limit: u64) -> Self {
        Self {
            sender,
            nonce,
            calldata,
            signature: vec![],
            gas_limit,
        }
    }
}
