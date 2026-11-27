
use askama::Template;
use axum::{
    extract::{Form, Path, State},
    response::{Html, Redirect},
};
use serde::Deserialize;
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    db,
    error::AppError,
    templates::{EditPostPage, IndexPage, NewPostPage, PostPage},
};

#[derive(Debug, Deserialize)]
pub struct PostForm {
    pub title: String,
    pub body: String,

    #[serde(default)]
    pub is_published: bool,
}


pub async fn index(State(pool): State<PgPool>) -> Result<Html<String>, AppError> {
    let posts = db::posts::list_published(&pool).await?;
    Ok(Html(IndexPage{posts}.render()?))
}

pub  async fn show(
    State(pool): State<PgPool>,
    Path(id): Path<Uuid>,
) -> Result<Html<String>, AppError>{
    let post = db::posts::find_by_id(&pool, id).await?;
    Ok(Html(PostPage{ post}.render()?))
    
}

pub async fn new_page() -> Result<Html<String>, AppError> {
    Ok(Html(NewPostPage.render()?))
}


pub async fn  edit_page(
    State(pool): State<PgPool>,
    Path(id): Path<Uuid>,
)-> Result<Html<String>, AppError> {
    let post = db::posts::find_by_id(&pool, id).await?;
    Ok(Html(EditPostPage {post}.render()?))
}


pub async fn create(
    State(pool): State<PgPool>,
    Form(form): Form<PostForm>,
) -> Result<Redirect, AppError> {
    let title = form.title.trim().to_string();
    if title.is_empty() {
        return Err(AppError::BadRequest("Title cannot be empty"));
    }

    let post = db::posts::insert(&pool, &title, form.body.trim(), form.is_published).await?;
    Ok(Redirect::to(&format!("/posts/{}", post.id)))
}


pub async fn update(
    State(pool): State<PgPool>,
    Path(id): Path<Uuid>,
    Form(form): Form<PostForm>,
) -> Result<Redirect, AppError> {
    let title = form.title.trim().to_string();
    if title.is_empty() {
        return Err(AppError::BadRequest("Title cannot be empty"));
    }

    db::posts::update(&pool, id, &title, form.body.trim(), form.is_published).await?;
    Ok(Redirect::to(&format!("/posts/{id}")))
}


pub async fn delete(
    State(pool): State<PgPool>,
    Path(id): Path<Uuid>,
) -> Result<Redirect, AppError> {
    db::posts::delete(&pool, id).await?;
    Ok(Redirect::to("/"))
    
}
