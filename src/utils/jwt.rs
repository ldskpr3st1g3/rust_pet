use chrono::{Duration, Utc};
use jsonwebtoken::{encode, Header, Algorithm};
use crate::models::auth::Claims;
use crate::state::AppState;

pub fn create_token(
    state: &AppState,
    user_id: i64,
    role: &str,
) -> anyhow::Result<String> {
    let now = Utc::now();
    let expiration = now + Duration::days(7);

    let claims = Claims {
        sub: user_id,
        role: role.to_string(),
        exp: expiration.timestamp() as usize,
    };

    let token = encode(
        &Header::new(Algorithm::HS256),
        &claims,
        &state.encoding_key,
    )?;

    Ok(token)
}