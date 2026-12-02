use crate::storage::storage::StorageManager;
use crate::protocol::schema::{Rel, Value};
use anyhow::Result;

impl StorageManager {

    pub fn insert_to_rel(&self, rel: &Rel, values: Vec<Value>) -> Result<bool> {
        
        Ok(true)
    }

}