use axum::response::IntoResponse;
use::axum::{extract::{State, Extension, Path},
    http::StatusCode,
    Json,
};
use std::sync::Arc;

use crate::{
    state::AppState,
    models::auth::CurrentUser,
};

pub async fn promote_to_admin(
    State(state): State<Arc<AppState>>,
    Extension(user): Extension<CurrentUser>,
    Path(target_user_id): Path<i64>,
) -> impl IntoResponse {
    if user.0.role != "admin" {
        return (StatusCode::FORBIDDEN, "Только администратор может назначать админов").into_response();
    }

    let rows = sqlx::query(
        r#"
            UPDATE users
            SET role_id = (SELECT id FROM roles WHERE name = 'admin')
            WHERE id = $1 AND role_id != (SELECT id FROM roles WHERE name = 'admin')
        "#
    )
    .bind(&target_user_id) // <-- Биндим ID из пути
    .execute(&state.db)
    .await
    .map(|r| r.rows_affected())
    .unwrap_or(0);

    if rows == 0 {
        (StatusCode::BAD_REQUEST, "Пользователь не найден или уже админ").into_response()
    } else {
        Json(serde_json::json!({"message":"Пользователь повышен до админа"})).into_response()
    }
}


pub async fn ban_user(
    State(state): State<Arc<AppState>>,
    Extension(user): Extension<CurrentUser>,
    Path(user_id): Path<i64>,
) -> impl IntoResponse {
    if user.0.role != "admin" {
        return (StatusCode::FORBIDDEN, "Только администратор может банить").into_response();
    }
    let rows = sqlx::query(
        r#"
        DELETE FROM users WHERE id = $1 AND id != $2
        "#
    )
    .bind(&user_id)
    .bind(&user.0.sub)
    .execute(&state.db)
    .await
    .map(|r| r.rows_affected())
    .unwrap_or(0);

    if rows == 0 {
        (StatusCode::BAD_REQUEST, "Либо пользователь не найден, либо это ты сам").into_response()
    }
    else {
        (StatusCode::OK, "Пользователь забанен").into_response()
    }
}