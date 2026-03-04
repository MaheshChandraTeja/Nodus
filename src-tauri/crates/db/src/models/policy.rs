



use serde::{Deserialize, Serialize};
use sqlx::FromRow;






#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Policy {
    
    pub id: String,
    
    pub mode: String,
    
    pub no_delete_on_source_delete: bool,
    
    pub trash_on_delete: bool,
    
    pub checksum: String,
    
    pub filters: String,
    
    pub created_at: String,
    
    pub updated_at: String,
}

impl Policy {
    
    #[inline]
    pub fn filters_json(&self) -> serde_json::Value {
        serde_json::from_str(&self.filters).unwrap_or(serde_json::json!({}))
    }
}
