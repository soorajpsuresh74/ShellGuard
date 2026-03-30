use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]

pub struct Tenant {
    pub id: String,
    pub name: String,
    pub description: String,
    pub version: u64,
    pub created_at: String,
    pub updated_at: String,
}