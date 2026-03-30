use serde::{Deserialize, Serialize};
use crete::models::roles::Role;

#[derive(Debug, Serialize, Deserialize, Clone)]

pub struct Client {
    pub id: String,
    pub name: String,
    pub description: String,
    pub version: u64,
    pub created_at: String,
    pub updated_at: String,
    pub roles: Vec<Role>,
}