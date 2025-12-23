use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use core::transaction::Transaction;
// use core::crypto::Hash; // Assuming Hash is available or we use a replacement key

// Simple in-memory Mempool
#[derive(Debug, Default, Clone)]
pub struct Mempool {
    // For now simplistic, just a map
    pub txs: Arc<Mutex<HashMap<Vec<u8>, Transaction>>>, 
}

impl Mempool {
    pub fn new() -> Self {
        Self {
            txs: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn add(&self, tx: Transaction) {
        // In real impl, hash the tx to get key
        // let hash = tx.hash(); 
        // For now, use signature or some dummy key
        let key = tx.signature.clone(); 
        self.txs.lock().unwrap().insert(key, tx);
    }

    pub fn size(&self) -> usize {
        self.txs.lock().unwrap().len()
    }
}
