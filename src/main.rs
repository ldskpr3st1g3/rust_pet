use axum::{Router, routing::post};
use tower_http::cors::CorsLayer;
use std::sync::Arc;
use tracing_subscriber;

use crate::handlers::admin::{promote_to_admin, ban_user};
use crate::handlers::weapons::{create_weapon, get_weapons, update_weapon, delete_weapon};
use crate::state::AppState;
use crate::handlers::auth::{register, login};
use crate::middleware::auth::auth_middleware;
use crate::handlers::forum::{create_post, delete_post, update_post, get_posts};
use crate::handlers::favorites::{add_favorite, get_favorites, remove_favorite};

mod state;
mod models;
mod utils;
mod handlers;
mod middleware;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();
    dotenvy::dotenv().ok();

    let state = Arc::new(AppState::new().await.expect("Не удалось инициализировать AppState"));

    let public_routes = Router::new()
        .route("/v1/register", post(register))
        .route("/v1/login", post(login));

    let protected_routes = Router::new()
    .route("/v1/weapons", axum::routing::get(get_weapons))
    .route("/v1/weapons", axum::routing::post(create_weapon))
        .route("/v1/weapons/{weapon_id}", axum::routing::put(update_weapon))
    .route("/v1/weapons/{weapon_id}", axum::routing::delete(delete_weapon))
    .route("/v1/admin/promote/{user_id}", axum::routing::patch(promote_to_admin))
    .route("/v1/favorites", axum::routing::get(get_favorites))
    .route("/v1/favorites/{weapon_id}", axum::routing::post(add_favorite))
    .route("/v1/favorites/{weapon_id}", axum::routing::delete(remove_favorite))
    .route("/v1/admin/ban/{user_id}", axum::routing::delete(ban_user))
    .route("/v1/forum",axum::routing::get(get_posts).post(create_post))
    .route("/v1/forum/{post_id}", axum::routing::put(update_post).delete(delete_post))
    .layer(axum::middleware::from_fn_with_state(
            state.clone(),
            auth_middleware,
        ));

        
    let app = Router::new()
        .nest("/api", public_routes.merge(protected_routes))
        .layer(CorsLayer::permissive())
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("🚀 Сервер запущен на http://localhost:3000");
    axum::serve(listener, app).await.unwrap();
}