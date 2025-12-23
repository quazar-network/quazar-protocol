use std::path::Path;
use std::sync::Arc;
use tracing::info;
use libmdbx::{Database, NoWriteMap};
pub mod revm_db;
use anyhow::Result;

#[derive(Clone)]
pub struct Storage {
    // Database<E> is the environment handle in libmdbx 0.6
    db: Arc<Database<NoWriteMap>>,
}

impl Storage {
    pub fn new(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        info!("Initializing MDBX database at {:?}", path);

        std::fs::create_dir_all(path)?;

        // Open database (Environment)
        // using default options for now
        let db = Database::open(path)?;
            
        Ok(Self { db: Arc::new(db) })
    }

    pub fn get_head(&self) -> Result<Option<u64>> {
        let tx = self.db.begin_ro_txn()?;
        // Open default table in RO mode
        let table = tx.open_table(None)?;
        let value = tx.get::<Vec<u8>>(&table, b"HEAD")?;
        
        if let Some(bytes) = value {
            // Assume u64 is 8 bytes
            if bytes.len() == 8 {
                let mut arr = [0u8; 8];
                arr.copy_from_slice(&bytes);
                return Ok(Some(u64::from_be_bytes(arr)));
            }
        }
        Ok(None)
    }

    pub fn set_head(&self, number: u64) -> Result<()> {
        let tx = self.db.begin_rw_txn()?;
        let table = tx.open_table(None)?;
        tx.put(&table, b"HEAD", &number.to_be_bytes(), libmdbx::WriteFlags::UPSERT)?;
        tx.commit()?;
        Ok(())
    }
}
