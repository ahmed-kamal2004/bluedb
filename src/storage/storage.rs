use super::super::constants::CATALOG_FILE_NAME;
use super::super::file::FileManager;
use crate::{
    pool::pool::BufPl,
    protocol::schema::{Rel, Value},
};
use anyhow::Result;
use std::sync::Arc;

macro_rules! init_check {
    ($self:expr, $catalog_fl_pth:expr) => {
        if !FileManager::is_directory_exists(&$self.db_pth) {
            return Err(anyhow::anyhow!(
                "StorageManager: Database directory {} does not exist",
                $self.db_pth
            ));
        }

        if !FileManager::is_file_exists(&$catalog_fl_pth) {
            return Err(anyhow::anyhow!(
                "StorageManager: Catalog file {} does not exist",
                $catalog_fl_pth
            ));
        }
    };
}

pub struct StorageManager {
    pub db_pth: String,
    pub buf_pool: Arc<BufPl>,
}

impl StorageManager {
    pub fn new(db_pth: String, buf_pool: Arc<BufPl>) -> Self {
        StorageManager { db_pth, buf_pool }
    }

    pub fn get_db_path(&self) -> &str {
        &self.db_pth
    }

    /* Catalog operations */
    /* TODO: optimize catalog file management and layout, using JSONs is not efficient */
    pub fn load_catalog(&self) -> Result<Vec<Rel>> {
        let catalog_fl_pth = format!("{}/{}", self.db_pth, CATALOG_FILE_NAME);

        init_check!(self, catalog_fl_pth);

        let catalog_data = match FileManager::read_whole_file(&catalog_fl_pth) {
            Ok(data) => data,
            Err(e) => {
                return Err(anyhow::anyhow!("Failed to read catalog file: {:?}", e));
            }
        };

        if catalog_data.is_empty() {
            return Ok(Vec::new());
        }

        let catalog = serde_json::de::from_slice(&catalog_data)?;
        Ok(catalog)
    }

    pub fn create_rel(&self, rel: Rel) -> Result<bool> {
        let catalog_fl_pth = format!("{}/{}", self.db_pth, CATALOG_FILE_NAME);
        let table_fl_pth = format!("{}/{}", self.db_pth, &rel.fl_nm);

        init_check!(self, catalog_fl_pth);

        if let Err(err) = FileManager::create_file(&table_fl_pth) {
            return Err(err);
        }

        let mut rels = self.load_catalog()?;
        rels.push(rel);
        let data = serde_json::ser::to_vec(&rels)?;
        FileManager::write_whole_file(&catalog_fl_pth, data)?;
        Ok(true)
    }

    pub fn delete_rel(&self, rel_name: &str) -> Result<()> {
        let catalog_fl_pth = format!("{}/{}", self.db_pth, CATALOG_FILE_NAME);

        init_check!(self, catalog_fl_pth);

        let mut catalog = self.load_catalog()?;
        if let Some(pos) = catalog.iter().position(|rel| rel.nm == rel_name) {
            catalog.remove(pos);
            let data = serde_json::ser::to_vec(&catalog)?;
            FileManager::write_whole_file(&catalog_fl_pth, data)?;
        };
        Ok(())
    }
}
