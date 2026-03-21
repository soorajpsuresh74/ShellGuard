use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct UserRole {
    pub user_id: u64,
    pub role_id: u64,
    pub created_at: String,
}

impl UserRole {
    pub const RELATIONSHIP_TYPE: &'static str = "HAS_ROLE";
}