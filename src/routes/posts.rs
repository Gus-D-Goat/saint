use axum::{
    routing::{get, post},
    Router,
};

use sqlx::PgPool;

use crate::handlers::posts;

pub fn  routes()-> Router<PgPool> {
    Router::new()
        .route("/", get(posts::index))
        .route("/post/new", get(posts::new_page))
        .route("/posts/{id}", get(posts::edit_page))
        .route("/posts/{id}/edit", get(posts::edit_page))
        .route("/posts", post(posts::create))
        .route("/posts/{id}/update", post(posts::update))
        .route("/posts/{id}/delete", post(posts::delete))
    
}
