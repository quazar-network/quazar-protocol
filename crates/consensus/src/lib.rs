use std::time::Duration;
use tracing::{info, debug};
use tokio::time;
use anyhow::Result;

pub mod mempool;
use mempool::Mempool;
use execution::Executor;
use core::block::{Block, Header};

use storage::Storage;

pub struct ConsensusService {
    mempool: Mempool,
    executor: Executor,
    storage: Storage,
}

impl ConsensusService {
    pub async fn new(storage: Storage) -> Result<Self> {
        Ok(Self {
            mempool: Mempool::new(),
            executor: Executor::new(storage.clone()),
            storage,
        })
    }

    pub async fn run(mut self) {
        info!("Consensus Engine Started (Quazar Consensus)");
        
        let mut block_height = self.storage.get_head().unwrap_or(Some(0)).unwrap_or(0);
        info!("Resuming from Block Height: {}", block_height);
        
        let mut interval = time::interval(Duration::from_secs(3)); 

        loop {
            interval.tick().await;
            block_height += 1;
            
            let tx_count = self.mempool.size();
            debug!("Mining Block #{} with {} transactions...", block_height, tx_count);

            // Create a Mock Block
            let header = Header {
                parent_hash: [0u8; 32], // Should load previous hash
                number: block_height,
                state_root: [0u8; 32],
                extrinsics_root: [0u8; 32],
                timestamp: 0,
            };
            let block = Block::new(header, vec![]); // Empty txs for now

            // Execute Block
            if let Err(e) = self.executor.execute_block(&block) {
                tracing::error!("Failed to execute block #{}: {:?}", block_height, e);
            } else {
                info!("Produced & Executed Block #{} (Transactions: {})", block_height, tx_count);
                // Save Head
                if let Err(e) = self.storage.set_head(block_height) {
                     tracing::error!("Failed to save head: {:?}", e);
                }
            }
        }
    }
}
