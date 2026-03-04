



use serde::{Deserialize, Serialize};
use sqlx::FromRow;


#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Receipt {
    
    pub id: String,
    
    pub run_id: String,
    
    pub merkle_root: String,
    
    pub manifest_hash: String,
    
    pub path: Option<String>,
    
    pub verified: i64,
    
    pub created_at: String,
}
