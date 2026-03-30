use crate::core::models::users::user::User;
use neo4rs::{query, Graph, Node};
use std::sync::Arc;

#[derive(Clone)]
pub struct UserRepository {
    graph: Arc<Graph>,
}

impl UserRepository {
    pub fn new(graph: Arc<Graph>) -> Self {
        Self { graph }
    }

    pub async fn find_by_username(&self, username: &str) -> Option<User> {
        println!("Searching for username: {}", username);

        let q = query("MATCH (u:User {username: $username}) RETURN u").param("username", username);

        let mut result = self.graph.execute(q).await.ok()?;

        if let Ok(Some(row)) = result.next().await {
            let node: Node = row.get("u").ok()?;

            let user = User {
                id: node.get("id").ok()?,
                username: node.get("username").ok()?,
                password_hash: node.get("password_hash").ok()?,
                email: node.get("email").ok()?,
                version: node.get::<i64>("version").ok()?.try_into().unwrap(),
                created_at: node.get("created_at").ok()?,
                updated_at: node.get("updated_at").ok()?,
            };
            Some(user)
        } else {
            println!("No user found in DB");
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
