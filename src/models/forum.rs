use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Deserialize)]
pub struct CreatePost {
    pub content: String,
}

#[derive(Serialize, FromRow)]
pub struct ForumPostResponse {
    pub id: i64,
    pub user_id: Option<i64>,
    pub author_name: Option<String>,
    pub content: String,
    pub created_at : String,
}

#[derive(Deserialize)]
pub struct UpdatePost {
    pub content: String,
}

