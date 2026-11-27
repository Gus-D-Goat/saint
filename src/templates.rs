use askama::Template;

use crate::db::posts::Post;

/// Home page: list of published posts.
#[derive(Template)]
#[template(path = "index.html")]
pub struct IndexPage {
    pub posts: Vec<Post>,
}

/// A single post.
#[derive(Template)]
#[template(path = "post.html")]
pub struct PostPage {
    pub post: Post,
}

/// The empty "new post" form.
#[derive(Template)]
#[template(path = "new_post.html")]
pub struct NewPostPage;

/// The "edit post" form, prefilled with the current post.
#[derive(Template)]
#[template(path = "edit_post.html")]
pub struct EditPostPage {
    pub post: Post,
}
