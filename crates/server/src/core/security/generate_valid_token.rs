pub struct Expiry {
    pub token: u64,
    pub refresh_token: u64,
}

pub struct GenerateValidToken {
    pub(crate) token: String,
    pub(crate) refresh_token: String,
}

pub struct UserToken {
    user_id: String,
    pub(crate) generated_tokens: GenerateValidToken,
}

use std::time::{SystemTime, UNIX_EPOCH};

use rand::{distributions::Alphanumeric, Rng};

impl UserToken {
    pub fn generate(user_id: String) -> (UserToken, Expiry) {
        // generate access token
        let token: String = rand::thread_rng()
            .sample_iter(&Alphanumeric)
            .take(30)
            .map(char::from)
            .collect();

        // generate refresh token
        let refresh_token: String = rand::thread_rng()
            .sample_iter(&Alphanumeric)
            .take(50)
            .map(char::from)
            .collect();

        // current time
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();

        // expiry times
        let expiry = Expiry {
            token: now + 15 * 60,                  // 15 minutes
            refresh_token: now + 7 * 24 * 60 * 60, // 7 days
        };

        // build struct
        let user_token = UserToken {
            user_id,
            generated_tokens: GenerateValidToken {
                token,
                refresh_token,
            },
        };

        (user_token, expiry)
    }
}
