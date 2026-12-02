use crate::{
    constants,
    protocol::schema::{Rel, RelTp::Table},
};

pub fn map_crt_tbl_strct_to_rel(crt_tbl_strct: &sqlparser::ast::CreateTable) -> Rel {
    Rel {
        nm: crt_tbl_strct.name.to_string(),
        id: 0, // This should be generated or fetched from somewhere
        cols: crt_tbl_strct
            .columns
            .iter()
            .map(|col| crate::protocol::schema::Col {
                nm: col.name.to_string(),
                dtp: match &col.data_type {
                    sqlparser::ast::DataType::Int(_) => crate::protocol::schema::Dtp::Integer,
                    sqlparser::ast::DataType::Float(_) => crate::protocol::schema::Dtp::Float,
                    sqlparser::ast::DataType::Varchar(_) => crate::protocol::schema::Dtp::String,
                    sqlparser::ast::DataType::Boolean => crate::protocol::schema::Dtp::Boolean,
                    sqlparser::ast::DataType::Date => crate::protocol::schema::Dtp::Date,
                    _ => unimplemented!("Data type not supported"),
                },
            })
            .collect(),
        tp: Table, // Set appropriate type if needed
        fl_nm: format!("{}{}", crt_tbl_strct.name, constants::TABLE_EXTENSION).to_string(),
    }
}
