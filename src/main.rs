use tokio;
use std::net::SocketAddr;
mod db;
mod handlers;
mod routes;
mod templates;
mod error;
#[tokio::main]
async fn main() {

   dotenvy::dotenv().ok();

   let pool= db::create_pool().await;
   db::run_migrations(&pool).await;

   let app = routes::router().with_state(pool);

   let port = std::env::var("PORT").unwrap_or_else(|_| "3000".to_string());
   let addr: SocketAddr = format!("0.0.0.0:{port}")
       .parse()
       .expect("PORT must be valid port number");

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("failed to bind - is the port already in use?");
    println!("listening at http:://{addr}");

    axum::serve(listener, app).await.expect("server error")
}
