use chrono::{DateTime, Utc};
use serde::Serialize;
use sqlx::PgPool;
use uuid::Uuid;

use crate::error::AppError;

/// One row of `posts`. Field names must match the column names in
/// ./migrations — sqlx maps them by name (the `FromRow` derive).
#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct Post {
    pub id: Uuid,
    pub title: String,
    pub body: String,
    pub is_published: bool,
    pub published_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Post {
    /// Date to show on pages, e.g. "November 23, 2026".
    pub fn published_display(&self) -> String {
        let date = self.published_at.unwrap_or(self.created_at);
        date.format("%B %e, %Y").to_string()
    }
}

/// Every published post, newest first — the home page.
pub async fn list_published(pool: &PgPool) -> Result<Vec<Post>, AppError> {
    let posts = sqlx::query_as::<_, Post>(
        "SELECT * FROM posts
         WHERE is_published = TRUE
         ORDER BY published_at DESC NULLS LAST",
    )
    .fetch_all(pool)
    .await?;

    Ok(posts)
}

/// One post by id. Missing row -> AppError::NotFound (404).
pub async fn find_by_id(pool: &PgPool, id: Uuid) -> Result<Post, AppError> {
    sqlx::query_as::<_, Post>("SELECT * FROM posts WHERE id = $1")
        .bind(id)
        .fetch_optional(pool)
        .await?
        .ok_or(AppError::NotFound)
}

/// Insert a new post and return the row that was created.
pub async fn insert(
    pool: &PgPool,
    title: &str,
    body: &str,
    is_published: bool,
) -> Result<Post, AppError> {
    let post = sqlx::query_as::<_, Post>(
        "INSERT INTO posts (title, body, is_published, published_at)
         VALUES ($1, $2, $3, CASE WHEN $3 THEN NOW() ELSE NULL END)
         RETURNING *",
    )
    .bind(title)
    .bind(body)
    .bind(is_published)
    .fetch_one(pool)
    .await?;

    Ok(post)
}

/// Overwrite title/body/publish state of an existing post.
pub async fn update(
    pool: &PgPool,
    id: Uuid,
    title: &str,
    body: &str,
    is_published: bool,
) -> Result<Post, AppError> {
    let post = sqlx::query_as::<_, Post>(
        "UPDATE posts
         SET title = $2,
             body = $3,
             is_published = $4,
             -- keep the first publish date, clear it when unpublished
             published_at = CASE WHEN $4 THEN COALESCE(published_at, NOW()) ELSE NULL END,
             updated_at = NOW()
         WHERE id = $1
         RETURNING *",
    )
    .bind(id)
    .bind(title)
    .bind(body)
    .bind(is_published)
    .fetch_optional(pool)
    .await?
    .ok_or(AppError::NotFound)?;

    Ok(post)
}

/// Delete a post. Returns how many rows were deleted (0 = it was already gone).
pub async fn delete(pool: &PgPool, id: Uuid) -> Result<u64, AppError> {
    let affected = sqlx::query("DELETE FROM posts WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await?
        .rows_affected();

    Ok(affected)
}
