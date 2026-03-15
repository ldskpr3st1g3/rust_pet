use axum::{
    extract::State,
    http::StatusCode,
    Json,
    response::IntoResponse,
};
use std::sync::Arc;
use crate::{
    state::AppState,
    models::auth::{RegisterRequest, LoginRequest, AuthResponse},
    utils::{jwt::create_token, password::{hash_password, verify_password}},
};
use sqlx::Row;

#[axum::debug_handler]
pub async fn register(
    State(state): State<Arc<AppState>>,
    Json(req): Json<RegisterRequest>,
) -> impl IntoResponse {
    let password_hash = match hash_password(&req.password) {
        Ok(h) => h,
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, "Ошибка хэширования").into_response(),
    };

    let role_id: i32 = match sqlx::query_scalar(
        "SELECT id FROM roles WHERE role_name = 'user'"
    )
    .fetch_one(&state.db)
    .await
    {
        Ok(id) => id,
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, "Роль 'user' не найдена").into_response(),
    };

    let user_id: i64 = match sqlx::query(
        r#"
        INSERT INTO users (username, email, password_hash, role_id)
        VALUES ($1, $2, $3, $4)
        RETURNING id
        "#
    )
    .bind(&req.username)
    .bind(&req.email)
    .bind(&password_hash)
    .bind(role_id)
    .fetch_one(&state.db)
    .await
    {
        Ok(row) => row.get("id"),
        Err(sqlx::Error::Database(e)) if e.constraint() == Some("users_email_key") => {
            return (StatusCode::CONFLICT, "Email уже занят").into_response();
        }
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, "Ошибка создания пользователя").into_response(),
    };

    let token = match create_token(&state, user_id, "user") {
        Ok(t) => t,
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, "Ошибка создания токена").into_response(),
    };

    Json(AuthResponse { token, user_id }).into_response()
}


#[axum::debug_handler]
pub async fn login(
    State(state): State<Arc<AppState>>,
    Json(req): Json<LoginRequest>,
) -> impl IntoResponse {
    let user = match sqlx::query(
        "SELECT id, password_hash, role_id FROM users WHERE email = $1"
    )
    .bind(&req.email)
    .fetch_optional(&state.db)
    .await
    {
        Ok(Some(u)) => u,
        _ => return (StatusCode::UNAUTHORIZED, "Неверный email или пароль").into_response(),
    };

    let password_hash: String = user.get("password_hash");
    if !verify_password(&req.password, &password_hash).unwrap_or(false) {
        return (StatusCode::UNAUTHORIZED, "Неверный email или пароль").into_response();
    }

    let role_id: i32 = user.get("role_id");
    let role_name: String = sqlx::query_scalar("SELECT role_name FROM roles WHERE id = $1")
        .bind(role_id)
        .fetch_one(&state.db)
        .await
        .unwrap_or_else(|_| "user".to_string());

    // ← ГЛАВНЫЙ ФИКС: турбофиш + явный тип
    let user_id: i64 = user.get::<i64, _>("id");

    let token = match create_token(&state, user_id, &role_name) {
        Ok(t) => t,
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, "Ошибка токена").into_response(),
    };

    Json(AuthResponse { token, user_id }).into_response()
}