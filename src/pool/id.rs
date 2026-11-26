use crate::error::BlueDbError;

#[derive(Debug, Hash, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct PageId {
    pub tbl_nm: String,
    pub index: i32,
}

impl PageId {
    pub fn new(tbl_nm: &str, index: i32) -> Self {
        Self {
            tbl_nm: tbl_nm.to_string(),
            index,
        }
    }

    pub fn parse(page_id: &str) -> Result<Self, BlueDbError> {
        let page_id = page_id.trim().to_string();
        let vls = page_id.split('-').collect::<Vec<_>>();

        if vls.len() != 2 {
            return Err(BlueDbError::InternalError);
        }

        let index = vls[1].trim().parse::<i32>();

        let Ok(index) = index else {
            return Err(BlueDbError::InternalError);
        };

        return Ok(PageId {
            tbl_nm: vls[0].to_string(),
            index,
        });
    }
}
