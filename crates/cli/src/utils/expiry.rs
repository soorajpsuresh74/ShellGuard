use std::time::{SystemTime, UNIX_EPOCH};
use common::models::LoginResponse;

pub fn calculate_expiry(login_response: &LoginResponse) -> u64 {
    let expires_at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
        + login_response.expires_in;

    expires_at
}