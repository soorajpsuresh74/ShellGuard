use std::sync::Arc;
use neo4rs::{Graph, query};
use crate::core::models::users::user::User;

#[derive(Clone)]
pub struct UserRepository {
    graph: Arc<Graph>,
}

impl UserRepository {
    pub fn new(graph: Arc<Graph>) -> Self {
        Self { graph }
    }

    pub async fn find_by_username(&self, username: &str) -> Option<User> {
        let q = query("MATCH (u:User {username: $username}) RETURN u").param("username", username);
        let mut result = self.graph.execute(q).await.ok()?;

        if let Ok(Some(row)) = result.next().await {
            row.get::<User>("u").ok()
        } else {
            None
        }
    }

    pub async fn count_users(&self) -> i64 {
        let q = query("MATCH (u:User) RETURN count(u) as count");
        let mut result = match self.graph.execute(q).await {
            Ok(res) => res,
            Err(_) => return -1, // Indicate an error
        };

        if let Ok(Some(row)) = result.next().await {
            row.get("count").unwrap_or(0)
        } else {
            0
        }
    }
}