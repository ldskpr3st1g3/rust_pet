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
        return (
            StatusCode::FORBIDDEN,
            "Только администратор может назначать админов",
        )
            .into_response();
    }

    let admin_role_id = match sqlx::query_scalar::<_, i32>(
        r#"SELECT id FROM roles WHERE role_name = 'admin' LIMIT 1"#
    )
    .fetch_optional(&state.db)
    .await
    {
        Ok(Some(id)) => id,
        Ok(None) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Роль admin не найдена в таблице roles",
            )
                .into_response();
        }
        Err(err) => {
            eprintln!("Ошибка получения admin role id: {:?}", err);
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Ошибка базы данных при поиске роли admin",
            )
                .into_response();
        }
    };

    let user_exists = match sqlx::query_scalar::<_, i64>(
        r#"SELECT id FROM users WHERE id = $1 LIMIT 1"#
    )
    .bind(target_user_id)
    .fetch_optional(&state.db)
    .await
    {
        Ok(Some(id)) => id,
        Ok(None) => {
            return (StatusCode::NOT_FOUND, "Пользователь не найден").into_response();
        }
        Err(err) => {
            eprintln!("Ошибка проверки пользователя: {:?}", err);
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Ошибка базы данных при проверке пользователя",
            )
                .into_response();
        }
    };

    let _ = user_exists;

    let rows_affected = match sqlx::query(
        r#"
            UPDATE users
            SET role_id = $1
            WHERE id = $2
              AND role_id IS DISTINCT FROM $1
        "#
    )
    .bind(admin_role_id)
    .bind(target_user_id)
    .execute(&state.db)
    .await
    {
        Ok(result) => result.rows_affected(),
        Err(err) => {
            eprintln!("Ошибка повышения до админа: {:?}", err);
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Ошибка базы данных при обновлении роли",
            )
                .into_response();
        }
    };

    if rows_affected == 0 {
        return (
            StatusCode::BAD_REQUEST,
            "Пользователь уже является администратором",
        )
            .into_response();
    }

    Json(serde_json::json!({
        "message": "Пользователь повышен до администратора"
    }))
    .into_response()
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