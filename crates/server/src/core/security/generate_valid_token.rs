use crate::core::models::users::user::User;

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,          
    pub tenant_id: String,
    pub role_id: Option<String>,
    pub exp: u64,
}

pub struct Expiry {
    pub token: u64,
    pub refresh_token: u64,
}

pub struct GenerateValidToken {
    pub(crate) token: String,
    pub(crate) refresh_token: String,
}

pub struct UserToken {
    pub user_id: String,
    pub tenant_id: String,
    pub generated_tokens: GenerateValidToken,
}

use std::time::{SystemTime, UNIX_EPOCH};
use jsonwebtoken::{encode, Header, EncodingKey};
use rand::{distributions::Alphanumeric, Rng};
use serde::{Deserialize, Serialize};


impl UserToken {
    pub fn generate(user: User) -> Result<(UserToken, Expiry), String> {

        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| "Time error")?
            .as_secs();

        let access_exp = now + 15 * 60; // 15 min
        let refresh_exp = now + 7 * 24 * 60 * 60; // 7 days

        let tenant_id = user
            .tenant_id
            .clone()
            .ok_or("User does not belong to a tenant")?;

        let claims = Claims {
            sub: user.id.clone(),
            tenant_id: tenant_id.clone(),
            role_id: user.role_id,
            exp: access_exp,
        };

        let secret = "super-secret-key";

        let token = encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(secret.as_ref()),
        )
        .map_err(|e| format!("JWT encode error: {}", e))?;

        let refresh_token: String = rand::thread_rng()
            .sample_iter(&Alphanumeric)
            .take(50)
            .map(char::from)
            .collect();

        let expiry = Expiry {
            token: access_exp,
            refresh_token: refresh_exp,
        };

        let user_token = UserToken {
            user_id: user.id,
            tenant_id,
            generated_tokens: GenerateValidToken {
                token,
                refresh_token,
            },
        };

        Ok((user_token, expiry))
    }
}