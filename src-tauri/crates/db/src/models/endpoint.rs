




use serde::{Deserialize, Serialize};
use sqlx::FromRow;






#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Endpoint {
    
    pub id: String,
    
    pub name: String,
    
    pub kind: String,
    
    pub description: Option<String>,
    
    pub config: String,
    
    pub created_at: String,
    
    pub updated_at: String,
}

impl Endpoint {
    
    
    
    #[inline]
    pub fn config_json(&self) -> serde_json::Value {
        serde_json::from_str(&self.config).unwrap_or(serde_json::json!({}))
    }
}
