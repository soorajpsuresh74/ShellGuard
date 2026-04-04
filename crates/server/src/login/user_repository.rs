use crate::core::models::users::user::User;
use crate::core::models::auth::refresh_token::RefreshToken;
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

    // TODO: Add the user tenant info permissions like tenant name for better JWT

    pub async fn find_by_username(&self, username: &str) -> Option<User> {
        println!("Searching for username: {}", username);

        let q = query(
            "MATCH (u:User {username: $username})\n\
            OPTIONAL MATCH (u)-[:HAS_ROLE]->(r:Role)\n\
            OPTIONAL MATCH (u)-[:BELONGS_TO]->(t:Tenant)\n\
            RETURN u, r.id AS role_id, t.id AS tenant_id"
        )
        .param("username", username);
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
                role_id: row.get::<Option<i64>>("role_id").ok()?.map(|id| id.try_into().unwrap()),
                tenant_id: row.get::<Option<String>>("tenant_id").ok()?,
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
            Err(_) => return -1,
        };

        if let Ok(Some(row)) = result.next().await {
            row.get("count").unwrap_or(0)
        } else {
            0
        }
    }

    pub async fn save_refresh_token(&self, user_id: &str, token: &str, expires_at: i64) -> Result<(), String> {
        let q = query(
            "MATCH (u:User {id: $user_id})\nCREATE (rt:RefreshToken {id: randomUUID(), token: $token, user_id: $user_id, expires_at: $expires_at})\nCREATE (u)-[:HAS_REFRESH_TOKEN]->(rt)"
        )
        .param("user_id", user_id)
        .param("token", token)
        .param("expires_at", expires_at);

        self.graph.run(q).await.map_err(|e| format!("Failed to save refresh token: {}", e))?;
        Ok(())
    }

    pub async fn find_refresh_token_owner(&self, token: &str) -> Option<(User, RefreshToken)> {
        let q = query(
            "MATCH (u:User)-[:HAS_REFRESH_TOKEN]->(rt:RefreshToken {token: $token})\n\
            OPTIONAL MATCH (u)-[:HAS_ROLE]->(r:Role)\n\
            OPTIONAL MATCH (u)-[:BELONGS_TO]->(t:Tenant)\n\
            RETURN u, rt, r.id AS role_id, t.id AS tenant_id"
        )
        .param("token", token);

        let mut result = self.graph.execute(q).await.ok()?;

        if let Ok(Some(row)) = result.next().await {
            let user_node: Node = row.get("u").ok()?;
            let token_node: Node = row.get("rt").ok()?;

            let user = User {
                id: user_node.get("id").ok()?,
                username: user_node.get("username").ok()?,
                password_hash: user_node.get("password_hash").ok()?,
                email: user_node.get("email").ok()?,
                version: user_node.get::<i64>("version").ok()?.try_into().unwrap(),
                created_at: user_node.get("created_at").ok()?,
                updated_at: user_node.get("updated_at").ok()?,
                role_id: row.get::<Option<i64>>("role_id").ok()?.map(|id| id.try_into().unwrap()),
                tenant_id: row.get::<Option<String>>("tenant_id").ok()?,
            };

            let rt = RefreshToken {
                id: token_node.get("id").ok()?,
                token: token_node.get("token").ok()?,
                user_id: token_node.get("user_id").ok()?,
                expires_at: token_node.get::<i64>("expires_at").ok()? as u64,
            };

            return Some((user, rt));
        }

        None
    }

    pub async fn invalidate_refresh_token(&self, token: &str) -> Result<(), String> {
        let q = query("MATCH (:User)-[r:HAS_REFRESH_TOKEN]->(rt:RefreshToken {token: $token}) DETACH DELETE rt")
            .param("token", token);

        self.graph.run(q).await.map_err(|e| format!("Failed to invalidate refresh token: {}", e))?;
        Ok(())
    }

    pub async fn user_has_permission(&self, username: &str, permission_name: &str) -> Result<bool, String> {
        let q = query(
            "MATCH (u:User {username: $username})-[:HAS_ROLE]->(r:Role)-[:HAS_PERMISSION]->(p:Permission {name: $permission_name}) RETURN count(p) as count"
        )
        .param("username", username)
        .param("permission_name", permission_name);

        let mut result = self.graph.execute(q).await.map_err(|e| format!("Query failed: {}", e))?;

        if let Ok(Some(row)) = result.next().await {
            let count: i64 = row.get("count").unwrap_or(0);
            Ok(count > 0)
        } else {
            Ok(false)
        }
    }

    pub async fn user_in_tenant_has_permission(&self, username: &str, tenant_name: &str, permission_name: &str) -> Result<bool, String> {
        let q = query(
            "MATCH (u:User {username: $username})-[:BELONGS_TO]->(t:Tenant {name: $tenant_name})-[:HAS_ROLE]->(r:Role)-[:HAS_PERMISSION]->(p:Permission {name: $permission_name}) RETURN count(p) as count"
        )
        .param("username", username)
        .param("tenant_name", tenant_name)
        .param("permission_name", permission_name);

        let mut result = self.graph.execute(q).await.map_err(|e| format!("Query failed: {}", e))?;

        if let Ok(Some(row)) = result.next().await {
            let count: i64 = row.get("count").unwrap_or(0);
            Ok(count > 0)
        } else {
            Ok(false)
        }
    }
}
