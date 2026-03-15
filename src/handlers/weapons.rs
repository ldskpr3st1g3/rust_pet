use axum::{
    Json, extract::{Extension, State, Path}, http::{ StatusCode}, response::{IntoResponse}
};

use std::sync::Arc;
use crate::{
    state::AppState,
    models::{weapon::{CreateWeapon, Weapon}, auth::CurrentUser},
};

use sqlx::Row;

pub async fn get_weapons(
    State(state): State<Arc<AppState>>,
    Extension(current_user): Extension<CurrentUser>,
) -> impl IntoResponse {
    println!(
        "👤 Запрос оружия от {} (роль: {})",
        current_user.0.sub,
        current_user.0.role
    );

    let weapons: Vec<Weapon> = match sqlx::query_as::<_, Weapon>(
        r#"
        SELECT 
            id,
            name,
            "type",
            manufacturer,
            caliber,
            image,
            description
        FROM weapons
        "#
    )
    .fetch_all(&state.db)
    .await
    {
        Ok(w) => w,
        Err(e) => {
            eprintln!("❌ Ошибка получения оружия: {:?}", e);
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Ошибка получения оружия: {}", e),
            )
                .into_response();
        }
    };

    Json(weapons).into_response()
}



pub async fn create_weapon(
    State(state): State<Arc<AppState>>,
    Extension(current_user): Extension<CurrentUser>,
    Json(payload): Json<CreateWeapon>,
) -> impl IntoResponse {
    if current_user.0.role != "admin" {
        return (StatusCode::FORBIDDEN, "Только администратор может управлять каталогом!").into_response();
    }

    let query_result = sqlx::query(
        r#"
        INSERT INTO weapons (name, "type", manufacturer, caliber, image, description)
        VALUES ($1, $2, $3, $4, $5, $6)
        RETURNING id
        "#
    )
    .bind(&payload.name)
    .bind(&payload.r#type)
    .bind(&payload.manufacturer)
    .bind(&payload.caliber)
    .bind(&payload.image)
    .bind(&payload.description)
    .fetch_one(&state.db)
    .await;

    let weapon_id: i64 = match query_result {
        Ok(row) => row.get::<i64, _>("id"),
        Err(e) => {
            eprintln!("❌ Ошибка создания оружия: {:?}", e);
            return (StatusCode::INTERNAL_SERVER_ERROR, 
                format!("Ошибка создания оружия: {}", e)
            ).into_response();
        }
    };

    Json(serde_json::json!({"id": weapon_id, "message": "Оружие добавлено"})).into_response()
}


pub async fn update_weapon(
    State(state): State<Arc<AppState>>,
    Extension(user): Extension<CurrentUser>,
    Path(weapon_id): Path<i64>,
    Json(payload): Json<CreateWeapon>
) -> impl IntoResponse {
    if user.0.role != "admin" {
        return (StatusCode::FORBIDDEN, "Только администратор может редактировать каталог").into_response();
    }
    let rows = sqlx::query(
        r#"
        UPDATE weapons 
        SET name=$1, type=$2, manufacturer=$3, caliber=$4, image=$5, desciption=$6
        WHERE id = $7
        "#
    )
    .bind(&payload.name)
    .bind(&payload.r#type)
    .bind(&payload.manufacturer)
    .bind(&payload.caliber)
    .bind(&payload.image)
    .bind(&payload.description)
    .bind(weapon_id)
    .execute(&state.db)
    .await
    .map(|r| r.rows_affected())
    .unwrap_or(0);

    if rows == 0 {
        (StatusCode::NOT_FOUND, "Оружие не найдено").into_response()
    }
    else {
        Json(serde_json::json!({"message": "Оружие обновено"})).into_response()
    }
}


pub async fn delete_weapon(
    State(state): State<Arc<AppState>>,
    Extension(user): Extension<CurrentUser>,
    Path(weapon_id): Path<i64>,
) -> impl IntoResponse {
    if user.0.role != "admin" {
        return (StatusCode::FORBIDDEN, "Редактировать каталог может только администратор").into_response();
    }

    let rows = sqlx::query(
        r#"
        DELETE FROM weapons WHERE id = $1
        "#
    )
    .bind(weapon_id)
    .execute(&state.db)
    .await
    .map(|r| r.rows_affected())
    .unwrap_or(0);

    if rows == 0 {
        (StatusCode::NOT_FOUND, "Оружие не найдено").into_response()
    }
    else {
        (StatusCode::OK, "Оружие удалено").into_response()
    }
}