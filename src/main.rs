use std::{env, fs};
use axum::Router;
use tower_http::services::ServeDir;

#[tokio::main]
async fn main() {
    fs::create_dir_all("./files/").unwrap();

    dotenvy::dotenv().ok();

    let port = env::var("PORT").unwrap_or_else(|_| "3000".to_string());
    let addr = format!("127.0.0.1:{}", port);

    let app = Router::new()
        .nest_service("/f", ServeDir::new("files"));

    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .unwrap();

    println!("Serving on {}", &addr);

    axum::serve(listener, app).await.unwrap();
}
