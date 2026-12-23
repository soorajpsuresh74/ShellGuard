use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use super::random_token;
use crate::domain::User;

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub iss: String,
    pub tenant_id: String,
    pub role_id: Option<String>,
    pub iat: u64,
    pub exp: u64,
}

#[derive(Clone)]
pub struct TokenService {
    encoding: EncodingKey,
    decoding: DecodingKey,
    issuer: String,
    pub access_ttl_secs: u64,
    pub refresh_ttl_secs: u64,
}

pub fn now_secs() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

impl TokenService {
    // NOTE: HS256 with a configured secret is an interim step. The next milestone
    // replaces this with asymmetric keys (EdDSA/RS256) published via a JWKS endpoint.
    pub fn new(secret: &str, issuer: String, access_ttl_secs: u64, refresh_ttl_secs: u64) -> Self {
        Self {
            encoding: EncodingKey::from_secret(secret.as_bytes()),
            decoding: DecodingKey::from_secret(secret.as_bytes()),
            issuer,
            access_ttl_secs,
            refresh_ttl_secs,
        }
    }

    pub fn issue_access_token(&self, user: &User) -> Result<String, String> {
        let now = now_secs();
        let claims = Claims {
            sub: user.id.clone(),
            iss: self.issuer.clone(),
            tenant_id: user.tenant_id.clone(),
            role_id: user.role_id.clone(),
            iat: now,
            exp: now + self.access_ttl_secs,
        };
        encode(&Header::new(Algorithm::HS256), &claims, &self.encoding)
            .map_err(|e| format!("JWT encode error: {e}"))
    }

    pub fn validate_access_token(&self, token: &str) -> Result<Claims, String> {
        let mut validation = Validation::new(Algorithm::HS256);
        validation.set_issuer(&[self.issuer.as_str()]);
        decode::<Claims>(token, &self.decoding, &validation)
            .map(|d| d.claims)
            .map_err(|e| format!("invalid token: {e}"))
    }

    /// 256 bits of entropy. Only its SHA-256 hash is ever stored.
    pub fn new_refresh_token(&self) -> String {
        random_token(32)
    }
}

pub fn hash_refresh_token(token: &str) -> String {
    let digest = Sha256::digest(token.as_bytes());
    digest.iter().map(|b| format!("{b:02x}")).collect()
}
