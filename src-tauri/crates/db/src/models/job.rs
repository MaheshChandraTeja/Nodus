




use serde::{Deserialize, Serialize};
use sqlx::FromRow;






#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Job {
    
    pub id: String,
    
    pub name: String,
    
    pub description: Option<String>,

    
    pub source: String,
    
    pub destination: String,

    
    pub enabled: bool,

    
    pub policy: Option<String>,
    
    pub schedule: Option<String>,

    
    pub created_at: String,
    
    pub updated_at: String,
}
