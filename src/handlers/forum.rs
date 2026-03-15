use axum::{
    extract::{Extension, State, Path},
    http::StatusCode,
    response::IntoResponse,
    Json,

};
use std::sync::Arc;
use crate::{
    state::AppState,
    models::forum::{CreatePost, ForumPostResponse, UpdatePost,},
    models::auth::CurrentUser,
};
use sqlx::Row;


pub async fn create_post(
    State(state): State<Arc<AppState>>,
    Extension(user): Extension<CurrentUser>,
    Json(payload): Json<CreatePost>,
) -> impl IntoResponse {
    
    if payload.content.trim().is_empty() {
        return (StatusCode::BAD_REQUEST, "Сообщение не может быть пустым").into_response();
    }

    match sqlx::query(
        "INSERT INTO forum_posts (user_id, content) VALUES ($1,$2)"
    )
    .bind(user.0.sub)
    .bind(&payload.content)
    .execute(&state.db)
    .await {
        Ok(_) => (StatusCode::CREATED, "Сообщение отправлено на форум").into_response(),
        Err(e) => {
            eprintln!("Ошибка Добавления поста {:?}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, "Ошибка сервера").into_response()
        }
    }
}


pub async fn get_posts(
    State(state): State<Arc<AppState>>,
) -> impl IntoResponse {

    let posts = match sqlx::query_as::<_, ForumPostResponse> (
        r#"
        SELECT
        p.id,
        p.user_id,
        u.username AS author_name,
        p.content,
        COALESCE(TO_CHAR(p.created_at, 'YYYY-MM-DD HH24:MI:SS'), '') AS created_at
        FROM forum_posts p
        LEFT JOIN users u ON p.user_id = u.id
        ORDER BY p.created_at DESC
        "#
    )
    .fetch_all(&state.db)
    .await {
        Ok(p) => p,
        Err(e) => {
            eprintln!("Ошибка: {:?}", e);
            return (StatusCode::INTERNAL_SERVER_ERROR, "Не удалось получить комментарии").into_response();
        }
    };
    Json(posts).into_response()

}


pub async fn delete_post(
    State(state): State<Arc<AppState>>,
    Extension(user): Extension<CurrentUser>,
    Path(post_id): Path<i64>,
) -> impl IntoResponse {
    
    let row = match sqlx::query("SELECT user_id FROM forum_posts WHERE id = $1")
    .bind(post_id)
    .fetch_optional(&state.db)
    .await {
        Ok(Some(r)) => r,
        Ok(None) => {
            return (StatusCode::OK, "Поста не существует").into_response();
        },
        Err(e) => {
            eprintln!("Ошибка в поиске поста {:?}", e);
            return (StatusCode::INTERNAL_SERVER_ERROR, "Ошибка сервера").into_response();
        }
    };
    let author_id: Option<i64> = row.try_get("user_id").unwrap_or(None);

    let is_owner = author_id.is_some() && author_id.unwrap() == user.0.sub;
    if &user.0.role != "admin" && !is_owner {
        return (StatusCode::FORBIDDEN, "Удалять чужие посты могут только админы").into_response();
    }

    match sqlx::query("DELETE FROM forum_posts WHERE id = $1")
    .bind(post_id)
    .execute(&state.db)
    .await {
        Ok(_) => (StatusCode::OK, "Пост удален").into_response(),
        Err(e) => {
            eprintln!("Ошибка удаления поста: {:?}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, "Ошибка сервера").into_response()
        }
    }
}


pub async fn update_post(
    State(state): State<Arc<AppState>>,
    Extension(user): Extension<CurrentUser>,
    Path(post_id): Path<i64>,
    Json(payload): Json<UpdatePost>,
) -> impl IntoResponse {
    let user_id: i64 = user.0.sub;
    let role = &user.0.role;

    if payload.content.trim().is_empty() {
        return (StatusCode::BAD_REQUEST, "Сообщение не может быть пустым").into_response();
    }

    let rows = match sqlx::query(
        r#"
        UPDATE forum_posts 
        SET content = $1
        WHERE id = $2 AND ($3 = 'admin' OR user_id = $4)
        "#
    )
    .bind(&payload.content)
    .bind(post_id)
    .bind(role)
    .bind(user_id)
    .execute(&state.db)
    .await 
    {
        Ok(result) => result.rows_affected(),
        Err(e) => {
            eprintln!("❌ Ошибка при обновлении поста: {:?}", e);
            return (StatusCode::INTERNAL_SERVER_ERROR, "Ошибка сервера").into_response();
        }
    };

    if rows == 0 {
        (StatusCode::FORBIDDEN, "Пост не найден или у вас нет прав на его изменение").into_response()
    } else {
        (StatusCode::OK, "Пост успешно обновлен").into_response()
    }
}