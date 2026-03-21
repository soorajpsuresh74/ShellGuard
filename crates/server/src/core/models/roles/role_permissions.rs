use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct RolePermission {
    pub role_id: u64,
    pub permission_id: u64,
    pub created_at: String,
}

impl RolePermission {
    pub const RELATIONSHIP_TYPE: &'static str = "HAS_PERMISSION";
}