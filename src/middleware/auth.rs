use axum::{extract::{State, Request},  http:: StatusCode,
middleware::Next, response::Response,};

use jsonwebtoken::{decode, Algorithm, Validation};
use std::sync::Arc;
use crate::{models::auth::{Claims, CurrentUser}, state::AppState};

pub async fn auth_middleware(
    State(state): State<Arc<AppState>>,
    mut req: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    let token = req
        .headers()
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .map(|t| t.trim())
        .ok_or(StatusCode::UNAUTHORIZED)?;

    let claims: Claims = match decode::<Claims>(
        token,
        &state.decoding_key,
        &Validation::new(Algorithm::HS256),
    ) {
        Ok(data) => data.claims,
        Err(_) => return Err(StatusCode::UNAUTHORIZED),
    };

    req.extensions_mut().insert(CurrentUser(claims));

    Ok(next.run(req).await)
}