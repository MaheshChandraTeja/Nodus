



use serde::{Deserialize, Serialize};
use sqlx::FromRow;


#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct ObjectRow {
    
    pub id: String,
    
    pub job_id: String,
    
    pub rel: String,
    
    pub size: Option<i64>,
    
    pub mtime: Option<i64>,
    
    pub hash: Option<String>,
    
    pub attrs: Option<String>,
    
    pub updated_at: String,
}
