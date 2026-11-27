pub mod posts;


use sqlx::{
    postgres::PgPoolOptions,
    PgPool,
};

pub async  fn create_pool() -> PgPool {
    let database_url = 
        std::env::var("DATABASE_URL").expect("DATABASE_URL must be set (it lives in the .env file)");

    PgPoolOptions::new()
        .max_connections(10)
        .connect(&database_url)
        .await
        .expect("failed to connect to the databse is 'docker compose up -d' running?")

}

pub async fn run_migrations(pool: &PgPool) {
    sqlx::migrate!("./migrations")
        .run(pool)
        .await 
        .expect("failed to run migrations - if the schema changed on disk reset docker with 'docker compose down -v' ");

    println!("migrations are up to date");
    
}
