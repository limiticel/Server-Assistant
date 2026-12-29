use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::shared::AppError;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: Uuid,
    pub role: String,
    pub exp: usize,
}

pub fn issue_access_token(user_id: Uuid, role: &str, secret: &str) -> Result<String, AppError> {
    issue_token(user_id, role, secret, Duration::hours(12))
}

pub fn issue_refresh_token(user_id: Uuid, role: &str, secret: &str) -> Result<String, AppError> {
    issue_token(user_id, role, secret, Duration::days(30))
}

fn issue_token(
    user_id: Uuid,
    role: &str,
    secret: &str,
    lifetime: Duration,
) -> Result<String, AppError> {
    let claims = Claims {
        sub: user_id,
        role: role.to_owned(),
        exp: (Utc::now() + lifetime).timestamp() as usize,
    };
    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|err| AppError::Internal(err.to_string()))
}

#[allow(dead_code)]
pub fn verify_access_token(token: &str, secret: &str) -> Result<Claims, AppError> {
    decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &Validation::default(),
    )
    .map(|data| data.claims)
    .map_err(|_| AppError::Unauthorized)
}

#[cfg(test)]
mod jwt_tests {
    use super::{issue_access_token, verify_access_token};
    use uuid::Uuid;

    #[test]
    fn access_token_roundtrips() {
        let user_id = Uuid::new_v4();
        let secret = "test-secret-please-change";
        let token = issue_access_token(user_id, "admin", secret).expect("should issue token");
        let claims = verify_access_token(&token, secret).expect("should verify token");
        assert_eq!(claims.sub, user_id);
        assert_eq!(claims.role, "admin");
    }

    #[test]
    fn verify_rejects_wrong_secret() {
        let token = issue_access_token(Uuid::new_v4(), "user", "right-secret").unwrap();
        assert!(verify_access_token(&token, "wrong-secret").is_err());
    }
}
