use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    Extension, Json,
};
use std::sync::Arc;
use crate::{
    state::AppState,
    models::{auth::CurrentUser,weapon::Weapon},

};

pub async fn add_favorite(
    State(state): State<Arc<AppState>>,
    Extension(user): Extension<CurrentUser>,
    Path(weapon_id): Path<i64>,
) -> impl IntoResponse {
    let weapon_exists = match sqlx::query_scalar::<_, i64>(
        r#"SELECT id FROM weapons WHERE id = $1 LIMIT 1"#
    )
    .bind(weapon_id)
    .fetch_optional(&state.db)
    .await
    {
        Ok(Some(id)) => id,
        Ok(None) => {
            return (StatusCode::NOT_FOUND, "Оружие не найдено").into_response();
        }
        Err(err) => {
            eprintln!("Ошибка проверки оружия: {:?}", err);
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Ошибка базы данных при проверке оружия",
            )
                .into_response();
        }
    };

    let _ = weapon_exists;

    match sqlx::query(
        r#"
            INSERT INTO user_favorites (user_id, weapon_id)
            VALUES ($1, $2)
            ON CONFLICT (user_id, weapon_id) DO NOTHING
        "#
    )
    .bind(user.0.sub)
    .bind(weapon_id)
    .execute(&state.db)
    .await
    {
        Ok(_) => Json(serde_json::json!({
            "message": "Оружие добавлено в избранное"
        }))
        .into_response(),
        Err(err) => {
            eprintln!("Ошибка добавления в избранное: {:?}", err);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Не удалось добавить оружие в избранное",
            )
                .into_response()
        }
    }
}

pub async fn remove_favorite(
    State(state): State<Arc<AppState>>,
    Extension(user): Extension<CurrentUser>,
    Path(weapon_id): Path<i64>,
) -> impl IntoResponse {
    match sqlx::query(
        r#"
            DELETE FROM user_favorites
            WHERE user_id = $1 AND weapon_id = $2
        "#
    )
    .bind(user.0.sub)
    .bind(weapon_id)
    .execute(&state.db)
    .await
    {
        Ok(result) => {
            if result.rows_affected() == 0 {
                return (
                    StatusCode::NOT_FOUND,
                    "Оружие не найдено в избранном",
                )
                    .into_response();
            }

            Json(serde_json::json!({
                "message": "Оружие удалено из избранного"
            }))
            .into_response()
        }
        Err(err) => {
            eprintln!("Ошибка удаления из избранного: {:?}", err);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Не удалось удалить оружие из избранного",
            )
                .into_response()
        }
    }
}

pub async fn get_favorites(
    State(state): State<Arc<AppState>>,
    Extension(user): Extension<CurrentUser>,
) -> impl IntoResponse {
    match sqlx::query_as::<_, Weapon>(
        r#"
            SELECT w.*
            FROM user_favorites uf
            JOIN weapons w ON w.id = uf.weapon_id
            WHERE uf.user_id = $1
            ORDER BY w.id DESC
        "#
    )
    .bind(user.0.sub)
    .fetch_all(&state.db)
    .await
    {
        Ok(weapons) => Json(weapons).into_response(),
        Err(err) => {
            eprintln!("Ошибка получения избранного: {:?}", err);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Не удалось получить избранное",
            )
                .into_response()
        }
    }
}