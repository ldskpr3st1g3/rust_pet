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
        Err(_) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Ошибка хэширования",
            )
                .into_response()
        }
    };

    let role_id: i32 = match sqlx::query_scalar(
        "SELECT id FROM roles WHERE role_name = 'user'"
    )
    .fetch_one(&state.db)
    .await
    {
        Ok(id) => id,
        Err(err) => {
            eprintln!("Ошибка получения роли user: {:?}", err);
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Роль 'user' не найдена",
            )
                .into_response();
        }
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
        Ok(row) => row.get::<i64, _>("id"),
        Err(sqlx::Error::Database(e)) if e.constraint() == Some("users_email_key") => {
            return (StatusCode::CONFLICT, "Email уже занят").into_response();
        }
        Err(err) => {
            eprintln!("Ошибка создания пользователя: {:?}", err);
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Ошибка создания пользователя",
            )
                .into_response();
        }
    };

    let token = match create_token(&state, user_id, "user") {
        Ok(t) => t,
        Err(err) => {
            eprintln!("Ошибка создания токена: {:?}", err);
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Ошибка создания токена",
            )
                .into_response();
        }
    };

    Json(AuthResponse {
        token,
        user_id,
        username: req.username,
        role: "user".to_string(),
    })
    .into_response()
}


pub async fn login(
    State(state): State<Arc<AppState>>,
    Json(req): Json<LoginRequest>,
) -> impl IntoResponse {
    let user = match sqlx::query(
        "SELECT id, username, password_hash, role_id FROM users WHERE email = $1"
    )
    .bind(&req.email)
    .fetch_optional(&state.db)
    .await
    {
        Ok(Some(u)) => u,
        Ok(None) => {
            return (
                StatusCode::UNAUTHORIZED,
                "Неверный email или пароль",
            )
                .into_response();
        }
        Err(err) => {
            eprintln!("Ошибка поиска пользователя при логине: {:?}", err);
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Ошибка базы данных при входе",
            )
                .into_response();
        }
    };

    let password_hash: String = user.get("password_hash");
    if !verify_password(&req.password, &password_hash).unwrap_or(false) {
        return (
            StatusCode::UNAUTHORIZED,
            "Неверный email или пароль",
        )
            .into_response();
    }

    let user_id: i64 = user.get::<i64, _>("id");
    let username: String = user.get::<String, _>("username");
    let role_id: i32 = user.get("role_id");

    let role_name: String = match sqlx::query_scalar(
        "SELECT role_name FROM roles WHERE id = $1"
    )
    .bind(role_id)
    .fetch_one(&state.db)
    .await
    {
        Ok(role) => role,
        Err(err) => {
            eprintln!("Ошибка получения роли пользователя: {:?}", err);
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Ошибка получения роли пользователя",
            )
                .into_response();
        }
    };

    let token = match create_token(&state, user_id, &role_name) {
        Ok(t) => t,
        Err(err) => {
            eprintln!("Ошибка создания токена: {:?}", err);
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Ошибка токена",
            )
                .into_response();
        }
    };

    Json(AuthResponse {
        token,
        user_id,
        username,
        role: role_name,
    })
    .into_response()
}