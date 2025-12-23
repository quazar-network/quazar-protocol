use revm::{
    db::CacheDB,
    primitives::{Address, TransactTo, ExecutionResult, TxEnv},
    Evm,
};
use core::transaction::Transaction;
use core::block::Block;
use storage::Storage;
use tracing::{info, debug};
use anyhow::Result;

pub struct Executor {
    // Wrap Storage in CacheDB for in-memory caching of writes before commit
    pub db: CacheDB<Storage>,
}

impl Executor {
    pub fn new(storage: Storage) -> Self {
        Self {
            db: CacheDB::new(storage),
        }
    }

    pub fn execute_block(&mut self, block: &Block) -> Result<()> {
        info!("Executing Block #{} with {} transactions", block.header.number, block.transactions.len());

        for tx in &block.transactions {
             self.execute_tx(tx)?;
        }

        Ok(())
    }

    fn execute_tx(&mut self, tx: &Transaction) -> Result<()> {
        let mut evm = Evm::builder()
            .with_db(self.db.clone())
            .build();

        let mut tx_env = TxEnv::default();
        tx_env.caller = Address::from_slice(&tx.sender);
        
        // Simple logic: if calldata is empty, transfer. If not, call.
        // For contract creation, we'd need a check (e.g. empty 'to' address).
        // Since our Transaction struct doesn't have 'to', let's assume 'Call' to a dummy address for now
        // or add 'to' field to Transaction later.
        // Temporary fix: Call a zero address.
        tx_env.transact_to = TransactTo::Call(Address::ZERO); 
        tx_env.data = tx.calldata.clone().into();
        
        *evm.tx_mut() = tx_env;

        let result = evm.transact_commit().map_err(|e| anyhow::anyhow!("EVM Error: {:?}", e))?;

        match result {
            ExecutionResult::Success { output, .. } => {
                debug!("Effect: {:?}", output);
            }
            ExecutionResult::Revert { output, .. } => {
                debug!("Revert: {:?}", output);
            }
            ExecutionResult::Halt { reason, .. } => {
                debug!("Halt: {:?}", reason);
            }
        }
        
        Ok(())
    }
}
