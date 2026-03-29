use jsonwebtoken::{decode, Algorithm, DecodingKey, Validation};
use serde::{Deserialize, Serialize};

// TODO: the validation section for each user and their generated token

#[derive(Debug, Serialize, Deserialize)]
struct Claims {
    user_id: String,
    exp: usize,
}

struct IsValidToken {
    user_id: String,
    token: String,
    refresh_token: String,
}

// impl IsValidToken {
//     fn validate_token(&self, secret: &str) -> bool {
//         let result = decode::<Claims>(
//             &self.token,
//             &DecodingKey::from_secret(secret.as_ref()),
//             &Validation::new(Algorithm::HS256),
//         );
//         result.is_ok();
//     }
//     true;
// }
