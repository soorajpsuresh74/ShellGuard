use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct User{
    pub id: String,
    pub username: String,
    pub password_hash: String,
    pub email: String,
    pub version: u64,
    pub created_at: String,
    pub updated_at: String,
    pub role_id: Option<String>,
    pub tenant_id: Option<String>,
}