

use serde::{Deserialize, Serialize};
use sqlx::FromRow;


#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Run {
    
    pub id: String,
    
    pub job_id: String,
    
    pub status: String,
    
    pub started_at: Option<String>,
    
    pub finished_at: Option<String>,
    
    pub stats: Option<String>,
    
    pub created_at: String,
}
